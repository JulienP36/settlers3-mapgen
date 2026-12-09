//! Deterministic inland basin selection and connected lake growth.

use super::{
    island_relief::{area_radius, local_points, signal},
    player_starts::{dilate, index, HEX},
    seed_stream::SeedStream,
    IslandKind,
};
use std::{cmp::Ordering, collections::BinaryHeap, f64::consts::PI};

pub(super) fn carve_lakes(
    side: usize,
    cells: &[usize],
    depth: &[i32],
    seed: u64,
    kind: IslandKind,
    labels: &mut [u8],
) -> (usize, usize) {
    let distributed = kind == IslandKind::Teams;
    let (quota, cap) = if distributed {
        (60_000, 8)
    } else {
        (125_000, 3)
    };
    let count = (cells.len() / quota).min(cap);
    if count == 0 {
        return (0, 0);
    }
    let area = cells.len() as f64;
    let target = if distributed {
        (area * 0.0025).round_ties_even().clamp(160.0, 900.0)
    } else {
        (area * 0.0075).round_ties_even().max(64.0)
    } as usize;
    let radius = area_radius(target);
    let island_radius = area_radius(cells.len());
    let max_depth = f64::from(cells.iter().map(|&i| depth[i]).max().unwrap());
    let center_depth = 24.0_f64.max(radius * 2.0).max(max_depth * 0.50);
    let shore_depth = 15.0_f64.max(radius * 1.4).max(max_depth * 0.35);
    let mut candidates: Vec<usize> = (0..cells.len())
        .filter(|&j| f64::from(depth[cells[j]]) >= center_depth)
        .collect();
    if candidates.len() < target * count {
        return (0, 0);
    }

    let points = local_points(cells, side);
    let seed_for_basins = seed + 32771;
    let field = normalized(signal(
        kind,
        &points,
        (island_radius * 0.35).max(24.0),
        seed as u32,
        true,
    ));
    candidates.sort_by(|&a, &b| field[a].total_cmp(&field[b]));
    let spacing = (radius * 3.8).max(island_radius * if distributed { 0.32 } else { 0.66 });
    let mut centres = Vec::new();
    for candidate in candidates {
        let (x, y) = points[candidate];
        if centres.iter().all(|&old: &usize| {
            let (ox, oy) = points[old];
            (x.abs_diff(ox).pow(2) + y.abs_diff(oy).pow(2)) as f64 >= spacing * spacing
        }) {
            centres.push(candidate);
            if centres.len() == count {
                break;
            }
        }
    }

    let mut lake = vec![false; labels.len()];
    let mut score = vec![0.0; labels.len()];
    let mut actual = 0;
    for (basin, centre) in centres.into_iter().enumerate() {
        let edge_seed = seed_for_basins + basin as u64 * 15485863 + 811;
        let edge = normalized(signal(
            kind,
            &points,
            (radius * 0.9).max(8.0),
            edge_seed as u32,
            false,
        ));
        let angle = SeedStream::from_seed_u64(seed_for_basins + basin as u64).uniform(0.0, PI);
        let (sine, cosine) = (libm::sin(angle), libm::cos(angle));
        let (cx, cy) = points[centre];
        let buffer = dilate(&lake, side, 5);
        let mut allowed = vec![false; labels.len()];
        // Keep the five-cell buffer and the outer shore buffer for every lake.
        for (j, &i) in cells.iter().enumerate() {
            allowed[i] = !buffer[i] && f64::from(depth[i]) >= shore_depth;
            let (x, y) = points[j];
            let dx = x as f64 - cx as f64;
            let dy = y as f64 - cy as f64;
            let major = (cosine * dx + sine * dy) / (radius * 1.35);
            let minor = (-sine * dx + cosine * dy) / (radius * 0.74);
            let distance = radius * (major * major + minor * minor).sqrt();
            score[i] = distance + radius * f64::from(0.80 * field[j] + 0.75 * edge[j]);
        }
        let added = grow(side, target, cells[centre], allowed, &score);
        if added.len() == target {
            actual += 1;
            for i in added {
                lake[i] = true;
                labels[i] = 0;
            }
        }
    }
    (actual, actual * target)
}

fn normalized(values: Vec<f32>) -> Vec<f32> {
    let mut sorted = values.clone();
    sorted.sort_unstable_by(f32::total_cmp);
    let quantile = |probability: f64| {
        let position = (sorted.len() - 1) as f64 * probability;
        let lower = position as usize;
        let a = f64::from(sorted[lower]);
        let b = f64::from(sorted[lower + 1]);
        let t = position.fract();
        if t < 0.5 {
            a + (b - a) * t
        } else {
            b - (b - a) * (1.0 - t)
        }
    };
    let low = quantile(0.05);
    let spread = (quantile(0.95) - low).max(1e-6);
    values
        .into_iter()
        .map(|x| ((f64::from(x) - low) / spread).clamp(0.0, 1.0) as f32)
        .collect()
}

struct Entry {
    score: f64,
    index: usize,
}

impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl Eq for Entry {}
impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Entry {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .score
            .total_cmp(&self.score)
            .then_with(|| other.index.cmp(&self.index))
    }
}

fn grow(
    side: usize,
    target: usize,
    centre: usize,
    mut available: Vec<bool>,
    score: &[f64],
) -> Vec<usize> {
    let mut selected = Vec::with_capacity(target);
    if !available[centre] {
        return selected;
    }
    let mut pending = BinaryHeap::from([Entry {
        score: score[centre],
        index: centre,
    }]);
    available[centre] = false;
    while let Some(Entry { index: i, .. }) = pending.pop() {
        selected.push(i);
        if selected.len() == target {
            break;
        }
        let (x, y) = ((i % side) as i32, (i / side) as i32);
        for (dx, dy) in HEX {
            if let Some(j) = index(side, x + dx, y + dy) {
                if available[j] {
                    available[j] = false;
                    pending.push(Entry {
                        score: score[j],
                        index: j,
                    });
                }
            }
        }
    }
    selected
}
