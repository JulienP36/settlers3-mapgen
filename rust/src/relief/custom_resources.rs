//! Semantic R4 Custom resource controls. Standard pipelines keep their own PRNG
//! and placement passes when no resource override is active.
use super::{
    island_noise::normal,
    island_resources::{random_point, write, zone},
    player_starts::{index, HEX},
    seed_stream::SeedStream,
    upgraded_resources::{compact_without_holes, Candidate},
    DecorationProfile, EngineMode, RiverProfile, StartMineralsProfile, StartObjectsProfile,
    StartSwampProfile, StoneProfile, TerrainProfile, TreeProfile,
};
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashSet, VecDeque},
    f64::consts::PI,
};

const FAMILIES: [u8; 5] = [0x10, 0x20, 0x30, 0x40, 0x50];
const CLASSIC_SHARES: [f64; 5] = [
    50.14668457514492,
    21.564399830340733,
    14.428106885338613,
    5.4750459493849855,
    8.385762759790753,
];
const UPGRADED_SHARES: [f64; 5] = [52.5, 22.5, 15.0, 5.0, 5.0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MineralAlgorithm {
    Classic,
    Upgraded,
    Random,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DepositVariation {
    Low,
    Normal,
    High,
}
#[derive(Clone, Debug, PartialEq)]
pub struct MineralProfile {
    pub algorithm: MineralAlgorithm,
    pub occupancy_percent: f64,
    pub shares: [f64; 5],
    pub variation: DepositVariation,
    pub mean: [u8; 5],
}
#[derive(Clone, Debug, PartialEq)]
pub struct FishProfile {
    pub fill_percent: f64,
    pub mean: u8,
    pub near_shore: bool,
    pub band: u16,
}
#[derive(Clone, Debug, PartialEq)]
pub struct CustomResources {
    pub minerals: MineralProfile,
    pub fish: FishProfile,
    pub rivers: Option<RiverProfile>,
    pub terrains: TerrainProfile,
    pub trees: TreeProfile,
    pub stones: StoneProfile,
    pub decorations: DecorationProfile,
    pub start_swamp: Option<StartSwampProfile>,
    pub start_objects: StartObjectsProfile,
    pub start_minerals: StartMineralsProfile,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceReport {
    pub mineral_support: usize,
    pub mineral_target: usize,
    pub mineral_targets: [usize; 5],
    pub mineral_cells: [usize; 5],
    pub fish_eligible: usize,
    pub fish_candidates: usize,
    pub fish_cells: usize,
    pub coastal_band_effective: bool,
}

impl CustomResources {
    pub fn preset(engine: EngineMode) -> Self {
        let classic = engine == EngineMode::Classic;
        Self {
            rivers: None,
            terrains: TerrainProfile::preset(engine),
            trees: TreeProfile::preset(engine),
            stones: StoneProfile::preset(engine),
            decorations: DecorationProfile::preset(engine),
            start_swamp: None,
            start_objects: StartObjectsProfile::default(),
            start_minerals: StartMineralsProfile::preset(engine),
            minerals: MineralProfile {
                algorithm: if classic {
                    MineralAlgorithm::Classic
                } else {
                    MineralAlgorithm::Upgraded
                },
                occupancy_percent: if classic { 53.0 } else { 90.0 },
                shares: if classic {
                    CLASSIC_SHARES
                } else {
                    UPGRADED_SHARES
                },
                variation: DepositVariation::Normal,
                mean: [if classic { 8 } else { 10 }; 5],
            },
            fish: FishProfile {
                fill_percent: if classic { 36.5 } else { 50.0 },
                mean: if classic { 8 } else { 10 },
                near_shore: !classic,
                band: 12,
            },
        }
    }

    /// Clamp the semantic values just as the R4 editor does. Keep raw mineral
    /// percentages independent; normalization only happens for quota allocation.
    pub fn normalized(&self, base: EngineMode) -> Self {
        fn pct(x: f64, fallback: f64, round: bool) -> f64 {
            let x = if x.is_finite() {
                x.clamp(0., 100.)
            } else {
                fallback
            };
            if round {
                (x * 10.).round_ties_even() / 10.
            } else {
                x
            }
        }
        let mut p = self.clone();
        let d = Self::preset(base);
        p.minerals.occupancy_percent = pct(
            p.minerals.occupancy_percent,
            d.minerals.occupancy_percent,
            true,
        );
        p.minerals.shares =
            std::array::from_fn(|i| pct(p.minerals.shares[i], d.minerals.shares[i], false));
        p.minerals.mean = p.minerals.mean.map(|v| v.clamp(1, 15));
        p.fish.fill_percent = pct(p.fish.fill_percent, d.fish.fill_percent, true);
        p.fish.mean = p.fish.mean.clamp(1, 15);
        p.fish.band = p.fish.band.clamp(1, 4096);
        p.terrains = p.terrains.normalized(base);
        p.trees = p.trees.normalized(base);
        p.stones = p.stones.normalized(base);
        p.decorations = p.decorations.normalized(base);
        let mean = p.start_objects.average_quantity;
        p.start_objects.average_quantity = if mean.is_finite() {
            (mean.clamp(1.0, 12.0) * 2.0).round() / 2.0
        } else {
            StartObjectsProfile::default().average_quantity
        };
        if let Some(rivers) = &mut p.rivers {
            rivers.rate_percent = if rivers.rate_percent.is_finite() {
                (rivers.rate_percent.clamp(0.0, 500.0) * 10.0).round_ties_even() / 10.0
            } else {
                100.0
            };
        }
        p
    }

    /// Deterministic R4 resource layer. The caller supplies the pass seed and
    /// optional reservation mask; no writes to terrain or object channels.
    pub fn place(
        &self,
        side: usize,
        terrain: &[u8],
        excluded: Option<&[bool]>,
        seed: u32,
    ) -> Result<(Vec<u8>, ResourceReport), String> {
        if !(2..=768).contains(&side)
            || terrain.len() != side * side
            || excluded.is_some_and(|m| m.len() != terrain.len())
        {
            return Err("Dimensions des ressources Custom invalides.".into());
        }
        self.validate()?;
        let mut rng = SeedStream::from_seed(seed);
        let (mut resources, support_count, total, quotas) =
            self.mineral_pass(side, terrain, excluded, false, &mut rng)?;
        let mut counts = [0; 5];
        for &v in &resources {
            if v >> 4 != 0 {
                counts[usize::from((v >> 4) - 1)] += 1;
            }
        }
        let (eligible, candidates, fish_cells, coastal) = fish(
            side,
            terrain,
            excluded,
            &self.fish,
            &mut resources,
            &mut rng,
        );
        Ok((
            resources,
            ResourceReport {
                mineral_support: support_count,
                mineral_target: total,
                mineral_targets: quotas,
                mineral_cells: counts,
                fish_eligible: eligible,
                fish_candidates: candidates,
                fish_cells,
                coastal_band_effective: coastal,
            },
        ))
    }
    pub(super) fn validate(&self) -> Result<(), String> {
        if !self.minerals.occupancy_percent.is_finite()
            || !(0.0..=100.0).contains(&self.minerals.occupancy_percent)
            || self
                .minerals
                .shares
                .iter()
                .any(|v| !v.is_finite() || !(0.0..=100.0).contains(v))
            || self.minerals.mean.iter().any(|v| !(1..=15).contains(v))
            || !self.fish.fill_percent.is_finite()
            || !(0.0..=100.0).contains(&self.fish.fill_percent)
            || !(1..=15).contains(&self.fish.mean)
            || !(1..=4096).contains(&self.fish.band)
        {
            return Err("Paramètres des ressources Custom invalides.".into());
        }
        Ok(())
    }

    pub(super) fn mineral_pass(
        &self,
        side: usize,
        terrain: &[u8],
        excluded: Option<&[bool]>,
        upgraded_engine: bool,
        rng: &mut SeedStream,
    ) -> Result<(Vec<u8>, usize, usize, [usize; 5]), String> {
        let support = support_mask(
            terrain,
            excluded,
            self.minerals.algorithm == MineralAlgorithm::Upgraded
                || (upgraded_engine && self.minerals.algorithm == MineralAlgorithm::Random),
        );
        let support_count = support.iter().filter(|&&v| v).count();
        let total = (support_count as f64 * self.minerals.occupancy_percent / 100.)
            .round_ties_even() as usize;
        let quotas = targets(total, self.minerals.shares)?;
        let mut resources = vec![0; terrain.len()];
        match self.minerals.algorithm {
            MineralAlgorithm::Random => {
                random_minerals(&support, quotas, &self.minerals, &mut resources, rng)
            }
            MineralAlgorithm::Classic => {
                classic_minerals(side, &support, quotas, &self.minerals, &mut resources, rng)
            }
            MineralAlgorithm::Upgraded => {
                upgraded_minerals(side, &support, quotas, &self.minerals, &mut resources, rng)
            }
        }
        Ok((resources, support_count, total, quotas))
    }
}

fn support_mask(terrain: &[u8], excluded: Option<&[bool]>, accessible_only: bool) -> Vec<bool> {
    terrain
        .iter()
        .enumerate()
        .map(|(i, &t)| {
            matches!(t, 32..=35 | 128 | 129)
                && (!accessible_only || t != 33)
                && !excluded.is_some_and(|m| m[i])
        })
        .collect()
}
pub(super) fn deposit_bounds(v: DepositVariation) -> (usize, usize) {
    match v {
        DepositVariation::Low => (24, 72),
        DepositVariation::Normal => (18, 105),
        DepositVariation::High => (12, 132),
    }
}
pub(super) fn targets(total: usize, shares: [f64; 5]) -> Result<[usize; 5], String> {
    let sum: f64 = shares.iter().sum();
    if total == 0 {
        return Ok([0; 5]);
    }
    if sum <= 0. {
        return Err(
            "La répartition des minerais est nulle alors que l’occupation est positive.".into(),
        );
    }
    let raw = shares.map(|v| total as f64 * (v / sum));
    let mut q = raw.map(|v| v.floor() as usize);
    let mut order = [0, 1, 2, 3, 4];
    order.sort_by(|&a, &b| raw[b].fract().total_cmp(&raw[a].fract()));
    for &i in order.iter().take(total - q.iter().sum::<usize>()) {
        q[i] += 1;
    }
    Ok(q)
}

fn quantities(count: usize, mean: u8, rng: &mut SeedStream) -> Vec<u8> {
    if mean == 8 {
        return rng.resource_quantities(count).collect();
    }
    bounded_quantities(count, mean, rng)
}

pub(super) fn bounded_quantities(count: usize, mean: u8, rng: &mut SeedStream) -> Vec<u8> {
    let low = u16::from(mean.saturating_sub(3).max(1));
    let high = u16::from(mean.saturating_add(3).min(15)) + 1;
    let mut values: Vec<_> = rng.int16_range(count, low, high).map(|v| v as u8).collect();
    let mut difference =
        count as i32 * i32::from(mean) - values.iter().map(|&v| i32::from(v)).sum::<i32>();
    while difference != 0 {
        let delta = difference.signum();
        let eligible: Vec<_> = values
            .iter()
            .enumerate()
            .filter_map(|(i, &v)| (1..=15).contains(&(i32::from(v) + delta)).then_some(i))
            .collect();
        let take = eligible.len().min(difference.unsigned_abs() as usize);
        for j in rng.choice(eligible.len(), take) {
            let v = &mut values[eligible[j]];
            *v = (i32::from(*v) + delta) as u8;
        }
        difference -= delta * take as i32;
    }
    values
}

fn random_minerals(
    support: &[bool],
    q: [usize; 5],
    p: &MineralProfile,
    resources: &mut [u8],
    rng: &mut SeedStream,
) {
    let total = q.iter().sum::<usize>();
    if total == 0 {
        return;
    }
    let cells: Vec<_> = support
        .iter()
        .enumerate()
        .filter_map(|(i, &s)| s.then_some(i))
        .collect();
    let order = rng.permutation(cells.len());
    let mut offset = 0;
    for k in 0..5 {
        for (&j, v) in order[offset..offset + q[k]]
            .iter()
            .zip(quantities(q[k], p.mean[k], rng))
        {
            resources[cells[j]] = FAMILIES[k] | v;
        }
        offset += q[k];
    }
}

fn radius(v: DepositVariation, rng: &mut SeedStream) -> i32 {
    let (a, b) = match v {
        DepositVariation::Low => (0.50, 0.90),
        DepositVariation::Normal => (0.30, 0.80),
        DepositVariation::High => (0.15, 0.65),
    };
    let d = rng.uniform(0., 1.);
    if d < a {
        3
    } else if d < b {
        4
    } else {
        5
    }
}

fn classic_minerals(
    side: usize,
    support: &[bool],
    q: [usize; 5],
    p: &MineralProfile,
    resources: &mut [u8],
    rng: &mut SeedStream,
) {
    let total = q.iter().sum::<usize>();
    if total == 0 {
        return;
    }
    let n = support.iter().filter(|&&v| v).count();
    const FILLS: [f64; 5] = [0.20, 0.26, 0.29, 0.28, 0.29];
    let mut goals = [0; 5];
    let mut survival = 1.0_f64;
    for k in (0..5).rev() {
        let prob = (q[k] as f64 / n as f64 / survival.max(1e-9)).min(0.98);
        goals[k] = (prob * n as f64).round_ties_even() as usize;
        survival *= 1. - prob;
    }
    let mut counts = [0; 5];
    for k in 0..5 {
        let mut written = 0;
        let mut touched = vec![false; support.len()];
        let min_progress = (37. * FILLS[k]).round_ties_even() as usize;
        for _ in 0..256.max(goals[k].max(1).div_ceil(min_progress) * 8) {
            if written >= goals[k] {
                break;
            }
            let r = radius(p.variation, rng);
            let fill = rng.uniform(FILLS[k], 1.);
            let Some(center) = random_point(side, rng, |i| support[i] && !touched[i]) else {
                break;
            };
            let cells = zone(side, center, r, fill, goals[k] - written, rng, |i| {
                support[i]
            });
            for (&i, v) in cells.iter().zip(quantities(cells.len(), p.mean[k], rng)) {
                write(resources, &mut counts, k, i, v);
                if !touched[i] {
                    touched[i] = true;
                    written += 1;
                }
            }
        }
    }
    let mut occupied = counts.iter().sum::<usize>();
    while occupied < total {
        let k = (0..5)
            .filter(|&i| q[i] > 0)
            .max_by_key(|&i| (q[i].saturating_sub(counts[i]), 5 - i))
            .unwrap();
        let r = radius(p.variation, rng);
        let available = |i: usize| support[i] && resources[i] == 0;
        let Some(center) = random_point(side, rng, available) else {
            break;
        };
        let cells = zone(side, center, r, 1., total - occupied, rng, available);
        occupied += cells.len();
        for (&i, v) in cells.iter().zip(quantities(cells.len(), p.mean[k], rng)) {
            write(resources, &mut counts, k, i, v);
        }
    }
    if occupied > total {
        let mut candidates: Vec<_> = resources
            .iter()
            .enumerate()
            .filter_map(|(i, &v)| {
                let k = usize::from(v >> 4);
                (k > 0 && counts[k - 1] > q[k - 1]).then_some(i)
            })
            .collect();
        if candidates.is_empty() {
            candidates = resources
                .iter()
                .enumerate()
                .filter_map(|(i, &v)| (v != 0).then_some(i))
                .collect();
        }
        for j in rng
            .permutation(candidates.len())
            .into_iter()
            .take(occupied - total)
        {
            resources[candidates[j]] = 0;
        }
    }
}

fn blob_sizes(total: usize, variation: DepositVariation, rng: &mut SeedStream) -> Vec<usize> {
    if total == 0 {
        return vec![];
    }
    let (low, high) = deposit_bounds(variation);
    if total < low {
        return vec![total];
    }
    // An infeasible count can otherwise make the R4 balancing loop non-terminating.
    let count = ((total as f64 / 55.).round_ties_even() as usize)
        .max(1)
        .min(total / low)
        .max(total.div_ceil(high));
    let mean = libm::log((total as f64 / count as f64).max(5.)) - 0.10;
    let raw: Vec<_> = (0..count)
        .map(|_| libm::exp(mean + 0.34 * normal(rng)).clamp(low as f64, high as f64))
        .collect();
    let sum: f64 = raw.iter().sum();
    let mut sizes: Vec<_> = raw
        .iter()
        .map(|v| (v / sum * total as f64).round_ties_even() as usize)
        .map(|v| v.clamp(low, high))
        .collect();
    let mut diff = total as isize - sizes.iter().sum::<usize>() as isize;
    while diff != 0 {
        let v = &mut sizes[rng.below(count)];
        if diff > 0 && *v < high {
            *v += 1;
            diff -= 1;
        } else if diff < 0 && *v > low {
            *v -= 1;
            diff += 1;
        }
    }
    sizes.sort_unstable_by_key(|&n| Reverse(n));
    sizes
}

fn grow(
    side: usize,
    target: usize,
    available: &[bool],
    candidates: &[usize],
    rng: &mut SeedStream,
) -> Option<Vec<usize>> {
    if candidates.is_empty() {
        return None;
    }
    let radius = (target as f64 / PI).sqrt() + 1e-6;
    for _ in 0..180 {
        let start = candidates[rng.below(candidates.len())];
        let (x0, y0) = (start % side, start / side);
        let angle = rng.uniform(0., 1.) * PI;
        let (ca, sa) = (libm::cos(angle), libm::sin(angle));
        let mut heap = BinaryHeap::new();
        let mut seen = HashSet::new();
        let mut chosen = Vec::new();
        heap.push(Candidate {
            priority: 0.,
            x: x0,
            y: y0,
        });
        seen.insert(start);
        while let Some(Candidate { x, y, .. }) = heap.pop() {
            chosen.push(y * side + x);
            if chosen.len() == target {
                break;
            }
            for (dx, dy) in HEX {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                let Some(i) = index(side, nx, ny) else {
                    continue;
                };
                if !available[i] || !seen.insert(i) {
                    continue;
                }
                let (dx, dy) = (nx - x0 as i32, ny - y0 as i32);
                let (mx, my) = (f64::from(2 * dx - dy), f64::from(2 * dy));
                let (u, v) = (ca * mx + sa * my, -sa * mx + ca * my);
                let priority = (u / radius).powi(2)
                    + (v / radius).powi(2)
                    + 0.045 * libm::sin(0.52 * u + 0.29 * v);
                heap.push(Candidate {
                    priority,
                    x: nx as usize,
                    y: ny as usize,
                });
            }
        }
        if chosen.len() == target && compact_without_holes(side, &chosen) {
            return Some(chosen);
        }
    }
    None
}

fn upgraded_minerals(
    side: usize,
    support: &[bool],
    q: [usize; 5],
    p: &MineralProfile,
    resources: &mut [u8],
    rng: &mut SeedStream,
) {
    let mut available = support.to_vec();
    let mut candidates: Vec<_> = support
        .iter()
        .enumerate()
        .filter_map(|(i, &v)| v.then_some(i))
        .collect();
    for k in 0..5 {
        let mut family = Vec::new();
        for size in blob_sizes(q[k], p.variation, rng) {
            candidates.retain(|&i| available[i]);
            let cells = grow(side, size, &available, &candidates, rng).unwrap_or_else(|| {
                rng.choice(candidates.len(), size.min(candidates.len()))
                    .into_iter()
                    .map(|j| candidates[j])
                    .collect()
            });
            for &i in &cells {
                available[i] = false;
            }
            family.extend(cells);
        }
        for (&i, v) in family.iter().zip(quantities(family.len(), p.mean[k], rng)) {
            resources[i] = FAMILIES[k] | v;
        }
    }
}

pub(super) fn fish(
    side: usize,
    terrain: &[u8],
    excluded: Option<&[bool]>,
    p: &FishProfile,
    resources: &mut [u8],
    rng: &mut SeedStream,
) -> (usize, usize, usize, bool) {
    let mut eligible = Vec::new();
    for (i, &t) in terrain.iter().enumerate() {
        if t <= 7 || matches!(t, 96..=99) {
            resources[i] = 0;
        }
        if t <= 7
            && i % side > 0
            && i % side < side - 1
            && i / side > 0
            && i / side < side - 1
            && !excluded.is_some_and(|m| m[i])
        {
            eligible.push(i);
        }
    }
    let eligible_count = eligible.len();
    let mut coastal = false;
    if p.near_shore {
        let mut distance = vec![u16::MAX; terrain.len()];
        let mut queue = VecDeque::new();
        for (i, &id) in terrain.iter().enumerate() {
            if id <= 7
                && HEX.iter().any(|&(dx, dy)| {
                    index(side, (i % side) as i32 + dx, (i / side) as i32 + dy)
                        .is_some_and(|j| terrain[j] == 48)
                })
            {
                distance[i] = 1;
                queue.push_back(i);
            }
        }
        while let Some(i) = queue.pop_front() {
            for (dx, dy) in HEX {
                if let Some(j) = index(side, (i % side) as i32 + dx, (i / side) as i32 + dy) {
                    if terrain[j] <= 7 && distance[j] == u16::MAX {
                        distance[j] = distance[i] + 1;
                        queue.push_back(j);
                    }
                }
            }
        }
        if eligible
            .iter()
            .any(|&i| distance[i] != u16::MAX && distance[i] >= p.band)
        {
            eligible.retain(|&i| distance[i] <= p.band);
            coastal = !eligible.is_empty();
        }
    }
    let n = eligible.len();
    let target = (n as f64 * p.fill_percent / 100.).round_ties_even() as usize;
    let selected = if target == 0 {
        vec![]
    } else if target == n {
        (0..n).collect()
    } else {
        rng.choice(n, target)
    };
    for (j, v) in selected.into_iter().zip(quantities(target, p.mean, rng)) {
        resources[eligible[j]] = v;
    }
    (eligible_count, n, target, coastal)
}

#[cfg(test)]
mod tests {
    use super::*;
    const TERRAIN: &[u8] = include_bytes!("../../tests/fixtures/custom_resources/terrain.bin");
    const EXCLUDED: &[u8] = include_bytes!("../../tests/fixtures/custom_resources/excluded.bin");
    #[test]
    fn custom_pass_matches_r4_all_three_algorithms_and_fish() {
        let excluded: Vec<_> = EXCLUDED.iter().map(|&v| v != 0).collect();
        for (algorithm, expected) in [
            (
                MineralAlgorithm::Classic,
                include_bytes!("../../tests/fixtures/custom_resources/legacy.bin").as_slice(),
            ),
            (
                MineralAlgorithm::Upgraded,
                include_bytes!("../../tests/fixtures/custom_resources/upgraded.bin").as_slice(),
            ),
            (
                MineralAlgorithm::Random,
                include_bytes!("../../tests/fixtures/custom_resources/random.bin").as_slice(),
            ),
        ] {
            let mut p = CustomResources::preset(EngineMode::Upgraded);
            p.minerals.algorithm = algorithm;
            p.minerals.occupancy_percent = 61.3;
            p.minerals.shares = [48., 26., 21., 5., 0.];
            p.minerals.mean = [8, 2, 15, 10, 1];
            p.fish = FishProfile {
                fill_percent: 37.5,
                mean: 11,
                near_shore: true,
                band: 3,
            };
            let (actual, report) = p.place(32, TERRAIN, Some(&excluded), 20261215).unwrap();
            let diff = actual.iter().zip(expected).filter(|(a, b)| a != b).count();
            assert_eq!(diff, 0, "{algorithm:?}, report {report:?}");
        }
    }
    #[test]
    fn profile_boundaries_and_coastal_fallback() {
        let mut p = CustomResources::preset(EngineMode::Classic);
        p.minerals.occupancy_percent = 0.;
        p.minerals.shares = [0.; 5];
        p.fish.band = 4096;
        p.fish.near_shore = true;
        p.fish.fill_percent = 100.;
        p.fish.mean = 15;
        let (r, m) = p.place(32, TERRAIN, None, 77).unwrap();
        assert!(!m.coastal_band_effective);
        assert_eq!(m.fish_cells, m.fish_eligible);
        assert_eq!(r.iter().filter(|&&v| v == 15).count(), m.fish_cells);
        p.minerals.occupancy_percent = 1.;
        assert!(p.place(32, TERRAIN, None, 77).is_err());
        p.minerals.mean = [0, 255, 3, 4, 5];
        p.fish.band = 0;
        let p = p.normalized(EngineMode::Classic);
        assert_eq!(p.minerals.mean, [1, 15, 3, 4, 5]);
        assert_eq!(p.fish.band, 1);
    }
}
