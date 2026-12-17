//! Standard Upgraded minerals and fish, using the R4 PRNGs and placement rules.

use super::{
    custom_resources::{bounded_quantities, deposit_bounds, targets, MineralProfile},
    island_noise::normal,
    player_starts::{index, HEX},
    python_random::PythonRandom,
    seed_stream::SeedStream,
};
use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, HashSet, VecDeque};
use std::f64::consts::PI;

// Native ID, reference cells, reference blobs, and default mineral share.
const FAMILIES: [(u8, usize, usize, f64); 5] = [
    (0x10, 28375, 500, 0.525),
    (0x20, 12202, 240, 0.225),
    (0x30, 8164, 165, 0.15),
    (0x40, 3098, 75, 0.05),
    (0x50, 4745, 100, 0.05),
];
const MIN_BLOB: usize = 18;
const MAX_BLOB: usize = 105;
const FISH_BAND: u16 = 12;

pub(super) fn place_minerals(
    side: usize,
    terrain: &[u8],
    rng: &mut SeedStream,
    pr: &mut PythonRandom,
    reservation: Option<&[bool]>,
) -> Result<Vec<u8>, String> {
    place_minerals_with_profile(side, terrain, rng, pr, reservation, None)
}

pub(super) fn place_minerals_with_profile(
    side: usize,
    terrain: &[u8],
    rng: &mut SeedStream,
    pr: &mut PythonRandom,
    reservation: Option<&[bool]>,
    profile: Option<&MineralProfile>,
) -> Result<Vec<u8>, String> {
    let mut available: Vec<_> = terrain
        .iter()
        .enumerate()
        .map(|(i, &id)| {
            matches!(id, 32 | 34 | 35 | 128 | 129) && !reservation.is_some_and(|mask| mask[i])
        })
        .collect();
    let mut candidates: Vec<_> = (0..terrain.len()).filter(|&i| available[i]).collect();
    let total = if let Some(p) = profile {
        (candidates.len() as f64 * p.occupancy_percent / 100.).round_ties_even() as usize
    } else {
        (candidates.len() as f64 * 0.9).round_ties_even() as usize
    };
    let quotas = if let Some(p) = profile {
        let sum: f64 = p.shares.iter().sum();
        if sum == 0. {
            targets(total, p.shares)?
        } else {
            let raw = p.shares.map(|v| total as f64 * v / sum);
            let mut rounded = raw.map(|v| v.round_ties_even() as usize);
            let first = rounded[..4].iter().sum::<usize>();
            if first > total || (first < total && raw[4] == 0.) {
                targets(total, p.shares)?
            } else {
                rounded[4] = total - first;
                rounded
            }
        }
    } else {
        split_quota(total)
    };
    let bounds = profile
        .map(|p| deposit_bounds(p.variation))
        .unwrap_or((MIN_BLOB, MAX_BLOB));
    let mut resources = vec![0; terrain.len()];

    for (k, (&(family, cells, blobs, _), target)) in FAMILIES.iter().zip(quotas).enumerate() {
        let count = (target as f64 * blobs as f64 / cells as f64).round_ties_even() as usize;
        let sizes = blob_sizes(target, count.max(1), rng, pr, bounds);
        let mut placed = 0;
        for size in sizes {
            candidates.retain(|&i| available[i]);
            let mut selected = None;
            if !candidates.is_empty() {
                for _ in 0..48 {
                    // The preset draws the aspect even when its bounds coincide.
                    let _ = pr.unit();
                    let angle = pr.unit() * PI;
                    selected = grow_ovoid(side, size, angle, &available, &candidates, pr);
                    if selected.is_some() {
                        break;
                    }
                }
            }
            let cells = match selected {
                Some(cells) => cells,
                None if side == 768 && reservation.is_none() => {
                    return Err(format!(
                        "Impossible de placer un gisement Amélioré {family:#04x}."
                    ))
                }
                None => rng
                    .choice(candidates.len(), size.min(candidates.len()))
                    .into_iter()
                    .map(|i| candidates[i])
                    .collect(),
            };
            let stock = if let Some(p) = profile {
                bounded_quantities(cells.len(), p.mean[k], rng)
            } else {
                quantities(cells.len(), rng)
            };
            for (&i, quantity) in cells.iter().zip(stock) {
                resources[i] = family | quantity;
                available[i] = false;
            }
            placed += cells.len();
        }
        if side == 768 && placed != target {
            return Err(format!(
                "Quota de minerai Amélioré incomplet {family:#04x} : {placed}/{target}."
            ));
        }
    }
    Ok(resources)
}

fn split_quota(total: usize) -> [usize; 5] {
    let share_sum: f64 = FAMILIES.iter().map(|family| family.3).sum();
    let raw = FAMILIES.map(|family| total as f64 * family.3 / share_sum);
    let mut targets = raw.map(|value| value.round_ties_even() as usize);
    let first_four = targets[..4].iter().sum::<usize>();
    if first_four <= total {
        targets[4] = total - first_four;
    } else {
        targets = raw.map(|value| value.floor() as usize);
        let remaining = total - targets.iter().sum::<usize>();
        let mut order = [0, 1, 2, 3, 4];
        order.sort_by(|&a, &b| raw[b].fract().total_cmp(&raw[a].fract()));
        for &i in &order[..remaining] {
            targets[i] += 1;
        }
    }
    targets
}

fn blob_sizes(
    total: usize,
    count: usize,
    rng: &mut SeedStream,
    pr: &mut PythonRandom,
    (low, high): (usize, usize),
) -> Vec<usize> {
    if total < low {
        return if total == 0 { Vec::new() } else { vec![total] };
    }
    let count = count.min(total / low).max(total.div_ceil(high));
    let mean = libm::log((total as f64 / count as f64).max(5.0)) - 0.10;
    let raw: Vec<_> = (0..count)
        .map(|_| libm::exp(mean + 0.34 * normal(rng)).clamp(low as f64, high as f64))
        .collect();
    let sum: f64 = raw.iter().sum();
    let mut sizes: Vec<_> = raw
        .iter()
        .map(|value| (value / sum * total as f64).round_ties_even() as usize)
        .map(|size| size.clamp(low, high))
        .collect();
    let mut difference = total as isize - sizes.iter().sum::<usize>() as isize;
    while difference != 0 {
        let size = &mut sizes[pr.below(count as u32) as usize];
        if difference > 0 && *size < high {
            *size += 1;
            difference -= 1;
        } else if difference < 0 && *size > low {
            *size -= 1;
            difference += 1;
        }
    }
    sizes.sort_unstable_by_key(|&size| Reverse(size));
    sizes
}

#[derive(PartialEq)]
pub(super) struct Candidate {
    pub(super) priority: f64,
    pub(super) x: usize,
    pub(super) y: usize,
}

impl Eq for Candidate {}
impl PartialOrd for Candidate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Candidate {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .priority
            .total_cmp(&self.priority)
            .then_with(|| other.x.cmp(&self.x))
            .then_with(|| other.y.cmp(&self.y))
    }
}

fn grow_ovoid(
    side: usize,
    target: usize,
    angle: f64,
    available: &[bool],
    candidates: &[usize],
    pr: &mut PythonRandom,
) -> Option<Vec<usize>> {
    let radius = (target as f64 / PI).sqrt() + 1e-6;
    let cosine = libm::cos(angle);
    let sine = libm::sin(angle);
    let mut heap = BinaryHeap::with_capacity(target * 2);
    let mut seen = HashSet::with_capacity(target * 3);
    let mut chosen = Vec::with_capacity(target);
    for _ in 0..180 {
        let start = candidates[pr.below(candidates.len() as u32) as usize];
        let (x0, y0) = (start % side, start / side);
        heap.clear();
        seen.clear();
        chosen.clear();
        heap.push(Candidate {
            priority: 0.0,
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
                let dx = nx - x0 as i32;
                let dy = ny - y0 as i32;
                let mx = f64::from(2 * dx - dy);
                let my = f64::from(2 * dy);
                let u = cosine * mx + sine * my;
                let v = -sine * mx + cosine * my;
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

pub(super) fn compact_without_holes(side: usize, cells: &[usize]) -> bool {
    let min_x = cells.iter().map(|i| i % side).min().unwrap();
    let max_x = cells.iter().map(|i| i % side).max().unwrap();
    let min_y = cells.iter().map(|i| i / side).min().unwrap();
    let max_y = cells.iter().map(|i| i / side).max().unwrap();
    let width = max_x - min_x + 1;
    let height = max_y - min_y + 1;
    let area = width * height;
    if (cells.len() as f64 / area as f64) < 0.32 {
        return false;
    }
    let mut visited = vec![false; area];
    for &i in cells {
        visited[(i / side - min_y) * width + i % side - min_x] = true;
    }
    let mut queue = VecDeque::new();
    for (i, seen) in visited.iter_mut().enumerate() {
        let (x, y) = (i % width, i / width);
        if !*seen && (x == 0 || y == 0 || x + 1 == width || y + 1 == height) {
            *seen = true;
            queue.push_back(i);
        }
    }
    while let Some(i) = queue.pop_front() {
        let (x, y) = ((i % width) as i32, (i / width) as i32);
        for (dx, dy) in HEX {
            let (nx, ny) = (x + dx, y + dy);
            if (0..width as i32).contains(&nx) && (0..height as i32).contains(&ny) {
                let j = ny as usize * width + nx as usize;
                if !visited[j] {
                    visited[j] = true;
                    queue.push_back(j);
                }
            }
        }
    }
    visited.into_iter().all(|seen| seen)
}

fn quantities(count: usize, rng: &mut SeedStream) -> Vec<u8> {
    let mut quantities: Vec<_> = rng
        .int16_range(count, 7, 14)
        .map(|value| value as u8)
        .collect();
    let mut difference = count as i32 * 10 - quantities.iter().map(|&q| i32::from(q)).sum::<i32>();
    while difference != 0 {
        let delta = difference.signum();
        let eligible: Vec<_> = quantities
            .iter()
            .enumerate()
            .filter_map(|(i, &q)| {
                let value = i32::from(q) + delta;
                (1..=15).contains(&value).then_some(i)
            })
            .collect();
        let take = eligible.len().min(difference.unsigned_abs() as usize);
        for i in rng.choice(eligible.len(), take) {
            let q = &mut quantities[eligible[i]];
            *q = (i32::from(*q) + delta) as u8;
        }
        difference -= delta * take as i32;
    }
    quantities
}

pub(super) fn place_fish(
    side: usize,
    terrain: &[u8],
    resources: &mut [u8],
    rng: &mut SeedStream,
    reservation: Option<&[bool]>,
) {
    let mut distances = vec![u16::MAX; terrain.len()];
    let mut queue = VecDeque::new();
    let mut eligible = Vec::new();
    for (i, &id) in terrain.iter().enumerate() {
        if id > 7 {
            continue;
        }
        let (x, y) = ((i % side) as i32, (i / side) as i32);
        if x > 0
            && y > 0
            && x < (side - 1) as i32
            && y < (side - 1) as i32
            && !reservation.is_some_and(|mask| mask[i])
        {
            eligible.push(i);
        }
        if HEX
            .into_iter()
            .any(|(dx, dy)| index(side, x + dx, y + dy).is_some_and(|j| terrain[j] == 48))
        {
            distances[i] = 1;
            queue.push_back(i);
        }
    }
    while let Some(i) = queue.pop_front() {
        let (x, y) = ((i % side) as i32, (i / side) as i32);
        for (dx, dy) in HEX {
            if let Some(j) = index(side, x + dx, y + dy) {
                if terrain[j] <= 7 && distances[j] == u16::MAX {
                    distances[j] = distances[i] + 1;
                    queue.push_back(j);
                }
            }
        }
    }
    if eligible
        .iter()
        .any(|&i| (FISH_BAND..u16::MAX).contains(&distances[i]))
    {
        eligible.retain(|&i| distances[i] <= FISH_BAND);
    }
    let count = (eligible.len() as f64 * 0.5).round_ties_even() as usize;
    let locations = rng.choice(eligible.len(), count);
    for (i, quantity) in locations.into_iter().zip(quantities(count, rng)) {
        resources[eligible[i]] = quantity;
    }
}
