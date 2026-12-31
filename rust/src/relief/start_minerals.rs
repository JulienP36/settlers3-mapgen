use std::collections::{BTreeSet, HashSet};

use super::{
    custom_resources::bounded_quantities,
    island_bonuses::{components, disc, ordered_centres},
    player_starts::{hex_distance, index, Point, HEX},
    python_random::PythonRandom,
    seed_stream::SeedStream,
    upgraded_resources::compact_without_holes,
    EngineMode, IslandCheck, StartSwampProfile,
};

pub const MAX_CORE_CELLS: usize = 820;
pub const MINERAL_KEYS: [&str; 5] = ["coal", "iron", "gold", "gems", "sulfur"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MineralZoneShape {
    Hexagon,
    Organic,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MineralZoneAllocation {
    Equal,
    Proportional,
    Custom,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StartMineralsProfile {
    pub enabled: bool,
    pub shape: MineralZoneShape,
    pub allocation: MineralZoneAllocation,
    pub radius: u8,
    pub total_core_cells: u16,
    pub active: [bool; 5],
    pub core_cells: [u16; 5],
    pub mean: [u8; 5],
}

impl StartMineralsProfile {
    pub fn preset(engine: EngineMode) -> Self {
        Self {
            enabled: false,
            shape: MineralZoneShape::Hexagon,
            allocation: MineralZoneAllocation::Equal,
            radius: 4,
            total_core_cells: 183,
            active: [true, true, true, false, false],
            core_cells: [61; 5],
            mean: [if engine == EngineMode::Classic { 8 } else { 10 }; 5],
        }
    }

    pub fn is_valid(self) -> bool {
        (1..=16).contains(&self.radius)
            && (1..=5 * MAX_CORE_CELLS).contains(&usize::from(self.total_core_cells))
            && self
                .core_cells
                .iter()
                .all(|n| (1..=MAX_CORE_CELLS).contains(&usize::from(*n)))
            && self.mean.iter().all(|n| (1..=15).contains(n))
    }

    pub fn targets(self, shares: [f64; 5]) -> [usize; 5] {
        let active = (0..5).filter(|&i| self.active[i]).collect::<Vec<_>>();
        let mut targets = [0; 5];
        if active.is_empty() {
            return targets;
        }
        match self.allocation {
            MineralZoneAllocation::Equal | MineralZoneAllocation::Custom => {
                let r = usize::from(self.radius);
                for i in active {
                    targets[i] = if self.allocation == MineralZoneAllocation::Equal {
                        1 + 3 * r * (r + 1)
                    } else {
                        usize::from(self.core_cells[i])
                    };
                }
            }
            MineralZoneAllocation::Proportional => {
                let total = usize::from(self.total_core_cells)
                    .clamp(active.len(), active.len() * MAX_CORE_CELLS);
                let mut weights = shares.map(|v| if v.is_finite() { v.max(0.0) } else { 0.0 });
                let mut sum = active.iter().map(|&i| weights[i]).sum::<f64>();
                if sum == 0.0 {
                    weights = [1.0; 5];
                    sum = active.len() as f64;
                }
                let mut order = active;
                let remainder = total - order.len();
                let raw = weights.map(|w| total as f64 * w / sum);
                for &i in &order {
                    targets[i] = 1
                        + ((remainder as f64 * weights[i] / sum) as usize).min(MAX_CORE_CELLS - 1);
                }
                order.sort_by(|&a, &b| {
                    raw[b]
                        .fract()
                        .total_cmp(&raw[a].fract())
                        .then(MINERAL_KEYS[b].cmp(MINERAL_KEYS[a]))
                });
                let mut remaining = total - targets.iter().sum::<usize>();
                while remaining > 0 {
                    for &i in &order {
                        if remaining > 0 && targets[i] < MAX_CORE_CELLS {
                            targets[i] += 1;
                            remaining -= 1;
                        }
                    }
                }
            }
        }
        targets
    }
}

#[derive(Default)]
pub(super) struct MineralLayer {
    cells: Vec<(usize, u8)>,
    pub(super) checks: Vec<IslandCheck>,
}

impl MineralLayer {
    pub(super) fn write_to(&self, resources: &mut [u8]) {
        for &(i, value) in &self.cells {
            resources[i] = value;
        }
    }
}

fn hexagonal(target: usize, rng: &mut SeedStream) -> Vec<Point> {
    let radius = (0..)
        .find(|&r| (1 + 3 * r * (r + 1)) as usize >= target)
        .unwrap();
    let mut inner = Vec::new();
    let mut ring = Vec::new();
    for y in -radius..=radius {
        for x in -radius..=radius {
            match hex_distance((x, y), (0, 0)).cmp(&radius) {
                std::cmp::Ordering::Less => inner.push((x, y)),
                std::cmp::Ordering::Equal => ring.push((x, y)),
                _ => {}
            }
        }
    }
    let remaining = target - inner.len();
    if remaining < ring.len() {
        let shift = rng.below(ring.len());
        ring.rotate_left(shift);
    }
    inner.extend(ring.into_iter().take(remaining));
    inner
}

fn organic(target: usize, rng: &mut SeedStream) -> Vec<Point> {
    use std::f64::consts::{PI, TAU};
    if target <= 3 {
        return hexagonal(target, rng);
    }
    let radius = libm::sqrt(target as f64 / PI);
    let domain = (radius * 2.6).ceil() as i32 + 5;
    for _ in 0..24 {
        let angle = rng.uniform(0.0, PI);
        let phase: [f64; 7] = std::array::from_fn(|_| rng.uniform(0.0, TAU));
        let (ca, sa) = (libm::cos(angle), libm::sin(angle));
        let aspect = libm::sqrt(rng.uniform(0.68, 1.42));
        let (a, b) = (radius * aspect, radius / aspect);
        let waves = [
            rng.uniform(0.04, 0.13),
            rng.uniform(0.16, 0.34),
            rng.uniform(0.08, 0.22),
            rng.uniform(0.035, 0.12),
            rng.uniform(0.015, 0.075),
        ];
        let priority = |(x, y): Point| {
            let (x, y) = (f64::from(2 * x - y), f64::from(2 * y));
            let (u, v) = (ca * x + sa * y, -sa * x + ca * y);
            let theta = if u == 0.0 && v == 0.0 {
                phase[0]
            } else {
                libm::atan2(v, u)
            };
            let angular = waves
                .iter()
                .zip([phase[3], phase[0], phase[1], phase[2], phase[4]])
                .enumerate()
                .map(|(i, (&wave, phase))| wave * libm::sin((i + 1) as f64 * theta + phase))
                .sum::<f64>();
            let score = (u / (a + 1e-6)).powi(2)
                + (v / (b + 1e-6)).powi(2)
                + angular
                + 0.055 * libm::sin(0.29 * u + 0.17 * v + phase[5])
                + 0.035 * libm::cos(0.21 * u - 0.27 * v + phase[6]);
            (score * 1.0e9).round() as i64
        };
        let mut frontier = BTreeSet::from([(priority((0, 0)), (0, 0))]);
        let mut seen = HashSet::from([(0, 0)]);
        let mut cells = Vec::new();
        while let Some((_, (x, y))) = frontier.pop_first() {
            cells.push((x, y));
            if cells.len() == target {
                break;
            }
            for (dx, dy) in HEX {
                let p = (x + dx, y + dy);
                if hex_distance(p, (0, 0)) <= domain && seen.insert(p) {
                    frontier.insert((priority(p), p));
                }
            }
        }
        let side = (2 * domain + 3) as usize;
        let ids = cells
            .iter()
            .map(|&(x, y)| index(side, x + domain + 1, y + domain + 1).unwrap())
            .collect::<Vec<_>>();
        if cells.len() == target && compact_without_holes(side, &ids) {
            return cells;
        }
    }
    hexagonal(target, rng)
}

fn footprint(core: Vec<Point>) -> Vec<(Point, u8)> {
    let mut envelope: Vec<_> = core.iter().map(|&p| (p, 32)).collect();
    let mut seen: HashSet<_> = core.iter().copied().collect();
    let mut frontier = core;
    // The third ring is reserved base grass for the outer transition.
    for terrain in [33, 17, 16] {
        let mut next = Vec::new();
        for (x, y) in frontier {
            for (dx, dy) in HEX {
                let p = (x + dx, y + dy);
                if seen.insert(p) {
                    next.push(p);
                    envelope.push((p, terrain));
                }
            }
        }
        frontier = next;
    }
    envelope
}

pub(super) fn plan(
    side: usize,
    terrain: &mut [u8],
    positions: &[Option<(u32, u32)>],
    reserved: &mut [bool],
    seed: u32,
    placement: StartSwampProfile,
    settings: StartMineralsProfile,
    shares: [f64; 5],
    grass_variants: bool,
) -> MineralLayer {
    let mut layer = MineralLayer::default();
    if !settings.enabled || !settings.active.into_iter().any(|enabled| enabled) {
        return layer;
    }
    let mut technical = vec![false; terrain.len()];
    let mut labels = vec![0; terrain.len()];
    let mut label = 0;
    components(
        side,
        &terrain.iter().map(|&id| id > 7).collect::<Vec<_>>(),
        |cells| {
            label += 1;
            for &i in cells.iter() {
                labels[i] = label;
            }
        },
    );
    let starts = positions
        .iter()
        .flatten()
        .map(|&(x, y)| (x as i32, y as i32))
        .collect::<Vec<_>>();
    for &p in &starts {
        for (_, i) in disc(side, p, if placement.force_extended { 14 } else { 10 }) {
            technical[i] = true;
        }
    }
    let mut rng = SeedStream::from_seed(seed);
    let mut search_rng = PythonRandom::new(seed, "rust_start_mineral_centres");
    let targets = settings.targets(shares);
    let mut complete = starts.len() == positions.len();
    for (family, target) in targets.into_iter().enumerate().filter(|&(_, n)| n != 0) {
        let resource = ((family + 1) as u8) << 4;
        for &start in &starts {
            let mass = labels[start.1 as usize * side + start.0 as usize];
            let legal = |i: usize| {
                let (x, y) = (i % side, i / side);
                x > 0
                    && y > 0
                    && x + 1 < side
                    && y + 1 < side
                    && labels[i] == mass
                    && !reserved[i]
                    && !technical[i]
                    && (terrain[i] == 16 || grass_variants && matches!(terrain[i], 18 | 19 | 24))
            };
            let centres = ordered_centres(side, start, placement, &mut search_rng, legal);
            let shape = footprint(match settings.shape {
                MineralZoneShape::Hexagon => hexagonal(target, &mut rng),
                MineralZoneShape::Organic => organic(target, &mut rng),
            });
            let centre = centres.into_iter().find(|&(x, y)| {
                shape
                    .iter()
                    .all(|&((dx, dy), _)| index(side, x + dx, y + dy).is_some_and(legal))
            });
            let Some((x, y)) = centre else {
                complete = false;
                continue;
            };
            let units = bounded_quantities(target, settings.mean[family], &mut rng);
            let mut units = units.into_iter();
            for ((dx, dy), id) in shape {
                let i = index(side, x + dx, y + dy).unwrap();
                terrain[i] = id;
                reserved[i] = true;
                if id == 32 {
                    layer.cells.push((i, resource | units.next().unwrap()));
                }
            }
        }
    }
    layer.checks.push(IslandCheck {
        label: "Zones minérales de départ complètes par joueur",
        passed: complete,
    });
    layer
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proportional_allocation_keeps_exact_total_and_limits_each_family() {
        let mut profile = StartMineralsProfile::preset(EngineMode::Classic);
        profile.allocation = MineralZoneAllocation::Proportional;
        profile.total_core_cells = 2000;
        let targets = profile.targets([100.0, 0.0, 0.0, 0.0, 0.0]);
        assert_eq!(targets[0], MAX_CORE_CELLS);
        assert_eq!(&targets[3..], &[0, 0]);
        assert_eq!(targets.iter().sum::<usize>(), 2000);
        profile.total_core_cells = 30;
        assert_eq!(profile.targets([0.0; 5]), [10, 10, 10, 0, 0]);
    }

    #[test]
    fn complete_footprints_are_reserved_and_impossible_zones_leave_no_marks() {
        let side = 192;
        let mut terrain = vec![16; side * side];
        let mut reserved = vec![false; side * side];
        let mut placement = StartSwampProfile::preset(super::super::Geography::Classic);
        let mut profile = StartMineralsProfile::preset(EngineMode::Classic);
        profile.enabled = true;
        profile.active = [true, false, false, false, false];
        profile.radius = 2;
        placement.distance_from_border = 512;
        let none = plan(
            side,
            &mut terrain,
            &[Some((90, 90))],
            &mut reserved,
            12,
            placement,
            profile,
            [0.0; 5],
            false,
        );
        assert!(!none.checks[0].passed);
        assert!(reserved.iter().all(|&b| !b));
        assert!(terrain.iter().all(|&id| id == 16));

        placement.distance_from_border = 0;
        let placed = plan(
            side,
            &mut terrain,
            &[Some((90, 90))],
            &mut reserved,
            12,
            placement,
            profile,
            [0.0; 5],
            false,
        );
        assert!(placed.checks[0].passed);
        assert_eq!(placed.cells.len(), 19);
        assert_eq!(terrain.iter().filter(|&&id| id == 33).count(), 18);
        assert_eq!(terrain.iter().filter(|&&id| id == 17).count(), 24);
        assert_eq!(reserved.iter().filter(|&&b| b).count(), 91);
    }
}
