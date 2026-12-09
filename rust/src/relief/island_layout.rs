//! Packing, contours and stable player labels for the R4 island presets.

use super::{
    distance_field::squared_grid_distances,
    island_noise::{gaussian, midpoint_signal, normal, octave_signal, simplex_wide, sum_f32},
    player_starts::{index, HEX},
    seed_stream::SeedStream,
};
use std::{
    cmp::Ordering,
    collections::{BinaryHeap, VecDeque},
    error::Error,
    fmt,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IslandKind {
    /// The rolling-relief source retained from the earlier Rust previews.
    Individual,
    /// The R4 default Individual Islands source.
    IndividualSimplex,
    Teams,
}

#[derive(Debug)]
pub enum IslandError {
    Side,
    Players,
    Teams,
    Packing,
}

impl fmt::Display for IslandError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Side => write!(
                out,
                "Taille insulaire attendue entre 256 et 768, multiple de 64"
            ),
            Self::Players => write!(
                out,
                "Nombre de joueurs incompatible avec la taille de carte"
            ),
            Self::Teams => write!(out, "Une équipe entre 0 et 20 est requise par joueur"),
            Self::Packing => write!(
                out,
                "Impossible de répartir les îles avec des chenaux navigables"
            ),
        }
    }
}
impl Error for IslandError {}

type Centre = (usize, usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IslandCalibration {
    pub amplitude_percent: u8,
    pub mountain: u8,
    pub snow: u8,
}

impl IslandCalibration {
    fn from_area(area: usize) -> Self {
        let radius = (area as f64 / std::f64::consts::PI).sqrt();
        let t = ((radius - 60.0) / 40.0).clamp(0.0, 1.0);
        let amplitude_percent = (50.0 + 50.0 * t * t * (3.0 - 2.0 * t)).round_ties_even() as u8;
        let amplitude = f64::from(amplitude_percent) / 100.0;
        let correction = ((100.0 - radius) / 40.0).clamp(0.0, 1.0);
        let compensation = amplitude.min(1.0 - amplitude);
        Self {
            amplitude_percent,
            mountain: (140.0 * amplitude + 30.0 * compensation * correction).round_ties_even()
                as u8,
            snow: (200.0 * amplitude + 16.0 * compensation * correction).round_ties_even() as u8,
        }
    }
}

pub struct IslandGeometry {
    side: usize,
    labels: Vec<u8>,
    pub(super) seed: u32,
    pub(super) kind: IslandKind,
    pub(super) relief_scale: Vec<usize>,
    pub centres: Vec<Centre>,
    pub contour_sizes: Vec<usize>,
    pub calibration: Vec<IslandCalibration>,
    /// One-based island label indexed by the original player slot.
    pub player_labels: Vec<u8>,
    pub channel: usize,
    pub layout_attempt: usize,
}

impl IslandGeometry {
    pub fn side(&self) -> usize {
        self.side
    }
    /// Row-major labels before relief and lakes. Ocean is zero.
    pub fn labels(&self) -> &[u8] {
        &self.labels
    }

    pub fn generate(
        side: usize,
        seed: u32,
        kind: IslandKind,
        teams: &[u8],
    ) -> Result<Self, IslandError> {
        const LIMITS: [usize; 9] = [4, 6, 8, 11, 15, 19, 20, 20, 20];
        if !(256..=768).contains(&side) || side % 64 != 0 {
            return Err(IslandError::Side);
        }
        let players = teams.len();
        if !(2..=LIMITS[(side - 256) / 64]).contains(&players) {
            return Err(IslandError::Players);
        }
        if teams.iter().any(|&id| id > 20) {
            return Err(IslandError::Teams);
        }
        let mut group_labels = [0; 21];
        let mut capacities = Vec::new();
        let mut player_labels = Vec::new();
        for &team in teams {
            let team = if kind == IslandKind::Teams { team } else { 0 };
            let mut label = group_labels[usize::from(team)];
            if label == 0 {
                capacities.push(0);
                label = capacities.len() as u8;
                if team != 0 {
                    group_labels[usize::from(team)] = label;
                }
            }
            capacities[usize::from(label - 1)] += 1;
            player_labels.push(label);
        }
        let contour_sizes = targets(side, kind, &capacities);
        Self::pack(
            side,
            seed,
            kind,
            capacities,
            contour_sizes,
            player_labels,
            false,
        )
    }

    /// The Continental preset uses one contour and a physical relief scale.
    /// Its land budget and elevation do not depend on players or teams.
    pub fn continental(side: usize, seed: u32) -> Result<Self, IslandError> {
        if !(256..=768).contains(&side) || side % 64 != 0 {
            return Err(IslandError::Side);
        }
        let terrain_cells = side.pow(2) as f64;
        let scale = (terrain_cells * continental_reference(side) / 100.0 / 60_000.0)
            .round_ties_even()
            .clamp(2.0, 8.0) as usize;
        let contour =
            (terrain_cells * continental_ocean_reference(side) / 100.0).round_ties_even() as usize;
        Self::pack(
            side,
            seed,
            IslandKind::Teams,
            vec![scale],
            vec![contour],
            Vec::new(),
            true,
        )
    }

    fn pack(
        side: usize,
        seed: u32,
        kind: IslandKind,
        capacities: Vec<usize>,
        contour_sizes: Vec<usize>,
        player_labels: Vec<u8>,
        continental: bool,
    ) -> Result<Self, IslandError> {
        let channel = 8.max((side as f64 * 0.015).round_ties_even() as usize);
        for layout_attempt in 0..12 {
            let (centres, owners) = layout(
                side,
                seed.wrapping_add(layout_attempt as u32 * 104729),
                &capacities,
            );
            let safe = safe_territories(&owners, side, channel.div_ceil(2));
            let mut labels = vec![0; side * side];
            let mut complete = true;
            for (i, &centre) in centres.iter().enumerate() {
                let label = (i + 1) as u8;
                let target = contour_sizes[i];
                let coast_seed = seed.wrapping_add(u32::from(label) * 7919);
                if !contour(
                    &mut labels,
                    &safe,
                    side,
                    centre,
                    label,
                    target,
                    coast_seed,
                    kind,
                ) {
                    complete = false;
                    break;
                }
            }
            if complete {
                return Ok(Self {
                    side,
                    labels,
                    seed,
                    kind,
                    centres,
                    calibration: if continental {
                        vec![IslandCalibration {
                            amplitude_percent: 100,
                            mountain: 140,
                            snow: 200,
                        }]
                    } else {
                        contour_sizes
                            .iter()
                            .copied()
                            .map(IslandCalibration::from_area)
                            .collect()
                    },
                    relief_scale: capacities,
                    contour_sizes,
                    player_labels,
                    channel,
                    layout_attempt,
                });
            }
        }
        Err(IslandError::Packing)
    }
}

fn interpolate(side: usize, samples: &[(usize, f64)]) -> f64 {
    for pair in samples.windows(2) {
        let [(a, first), (b, second)] = [pair[0], pair[1]];
        if side <= b {
            return first + (side.saturating_sub(a) as f64) * (second - first) / (b - a) as f64;
        }
    }
    samples.last().unwrap().1
}

fn continental_reference(side: usize) -> f64 {
    if side < 384 {
        let inland = (1.0 - 2.0 * 40.26 / side as f64).max(0.0);
        56.5_f64.max(inland * inland * 100.0)
    } else {
        interpolate(
            side,
            &[
                (384, 61.77),
                (448, 67.54),
                (512, 70.33),
                (576, 74.61),
                (640, 77.08),
                (704, 78.51),
                (768, 79.78),
            ],
        )
    }
}

fn continental_ocean_reference(side: usize) -> f64 {
    continental_reference(side)
        + interpolate(side, &[(256, 0.0), (384, 3.0), (512, 2.25), (768, 1.5)])
}

fn targets(side: usize, kind: IslandKind, capacities: &[usize]) -> Vec<usize> {
    let count = capacities.len();
    let base = 56.5;
    if kind != IslandKind::Teams {
        return vec![
            (side.pow(2) as f64 * base / 100.0 / count as f64).round_ties_even() as usize;
            count
        ];
    }
    let ocean = continental_ocean_reference(side);
    let percent = base + (ocean - base) / count as f64;
    let total = (side.pow(2) as f64 * percent / 100.0).round_ties_even() as usize;
    let players = capacities.iter().sum::<usize>();
    let mut amounts: Vec<_> = capacities
        .iter()
        .map(|&load| total * load / players)
        .collect();
    let remaining = total - amounts.iter().sum::<usize>();
    let mut order: Vec<_> = (0..count).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(total * capacities[i] % players));
    for i in order.into_iter().take(remaining) {
        amounts[i] += 1;
    }
    amounts
}

fn layout(side: usize, seed: u32, capacities: &[usize]) -> (Vec<Centre>, Vec<u8>) {
    let count = capacities.len();
    let spacing = side as f64 / (count as f64).sqrt();
    let step = 2.max(side / 96);
    let margin = 8.max((side as f64 * 0.018).round_ties_even() as usize);
    let points: Vec<_> = (margin..side - margin)
        .step_by(step)
        .flat_map(|y| {
            (margin..side - margin)
                .step_by(step)
                .map(move |x| (x as f32, y as f32))
        })
        .collect();
    let mut rng = SeedStream::from_seed(seed);
    let mut centres: Vec<_> = rng
        .choice(points.len(), count)
        .into_iter()
        .map(|i| points[i])
        .collect();
    let mut weights = vec![0.0_f32; count];
    let total = capacities.iter().sum::<usize>() as f32;
    let targets: Vec<_> = capacities
        .iter()
        .map(|v| points.len() as f32 * *v as f32 / total)
        .collect();
    for _ in 0..50 {
        let mut sums = vec![(0.0_f32, 0.0_f32, 0); count];
        for &(x, y) in &points {
            let mut owner = 0;
            let mut best = f32::INFINITY;
            for (i, &(cx, cy)) in centres.iter().enumerate() {
                let (dx, dy) = (x - cx, y - cy);
                let cost = dx * dx + dy * dy - weights[i];
                if cost < best {
                    best = cost;
                    owner = i;
                }
            }
            sums[owner].0 += x;
            sums[owner].1 += y;
            sums[owner].2 += 1;
        }
        for (i, &(sx, sy, n)) in sums.iter().enumerate() {
            if n > 0 {
                centres[i].0 += 0.65 * (sx / n as f32 - centres[i].0);
                centres[i].1 += 0.65 * (sy / n as f32 - centres[i].1);
            } else {
                centres[i] = points[rng.below(points.len())];
            }
            let target = targets[i];
            weights[i] = (f64::from(weights[i])
                + f64::from((target - n as f32) / target) * spacing.powi(2) * 0.15)
                as f32;
        }
        let mean = weights.iter().sum::<f32>() / count as f32;
        for w in &mut weights {
            *w -= mean;
        }
    }
    let lower = margin as f64 + spacing * 0.28;
    let upper = (side - margin) as f64 - spacing * 0.28;
    let centres: Vec<_> = centres
        .into_iter()
        .map(|(x, y)| {
            let moved = |v: f32, rng: &mut SeedStream| {
                f64::from((f64::from(v) + spacing * 0.055 * normal(rng)) as f32).clamp(lower, upper)
            };
            (moved(x, &mut rng), moved(y, &mut rng))
        })
        .collect();
    let mut owners = vec![0; side * side];
    for y in margin..side - margin {
        for x in margin..side - margin {
            let u = x as f64 / (spacing * 0.7);
            let v = y as f64 / (spacing * 0.7);
            let wx =
                x as f64 + spacing * 0.22 * f64::from(simplex_wide(u, v, seed.wrapping_add(811)));
            let wy =
                y as f64 + spacing * 0.22 * f64::from(simplex_wide(u, v, seed.wrapping_add(977)));
            let mut best = f32::INFINITY;
            for (i, &(cx, cy)) in centres.iter().enumerate() {
                let cost = (wx - cx).powi(2) + (wy - cy).powi(2) - f64::from(weights[i]);
                if cost < f64::from(best) {
                    owners[y * side + x] = (i + 1) as u8;
                    best = cost as f32;
                }
            }
        }
    }
    let centres = centres
        .into_iter()
        .map(|(x, y)| (x.round_ties_even() as usize, y.round_ties_even() as usize))
        .collect();
    (centres, owners)
}

fn safe_territories(owners: &[u8], side: usize, setback: usize) -> Vec<u8> {
    let mut distance = vec![0; owners.len()];
    let mut queue = VecDeque::new();
    for (i, &owner) in owners.iter().enumerate() {
        if owner == 0 {
            continue;
        }
        let (x, y) = ((i % side) as i32, (i / side) as i32);
        if HEX
            .into_iter()
            .any(|(dx, dy)| index(side, x + dx, y + dy).is_none_or(|j| owners[j] != owner))
        {
            distance[i] = 1;
            queue.push_back(i);
        }
    }
    while let Some(i) = queue.pop_front() {
        if distance[i] >= setback {
            continue;
        }
        let (x, y) = ((i % side) as i32, (i / side) as i32);
        for (dx, dy) in HEX {
            if let Some(j) = index(side, x + dx, y + dy) {
                if distance[j] == 0 && owners[j] == owners[i] {
                    distance[j] = distance[i] + 1;
                    queue.push_back(j);
                }
            }
        }
    }
    owners
        .iter()
        .zip(distance)
        .map(|(&id, depth)| if depth == 0 { id } else { 0 })
        .collect()
}

#[derive(Clone, Copy)]
struct QueueCell(f64, usize);
impl PartialEq for QueueCell {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl Eq for QueueCell {}
impl PartialOrd for QueueCell {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for QueueCell {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .0
            .total_cmp(&self.0)
            .then_with(|| other.1.cmp(&self.1))
    }
}

struct Domain {
    width: usize,
    height: usize,
    safe: Vec<bool>,
    centre: usize,
}
impl Domain {
    fn neighbours<'a>(
        &'a self,
        cell: usize,
        offsets: &'a [(i32, i32)],
    ) -> impl Iterator<Item = usize> + 'a {
        let (x, y) = ((cell % self.width) as i32, (cell / self.width) as i32);
        offsets.iter().filter_map(move |&(dx, dy)| {
            let (x, y) = (x + dx, y + dy);
            ((0..self.width as i32).contains(&x) && (0..self.height as i32).contains(&y))
                .then(|| y as usize * self.width + x as usize)
        })
    }

    fn component(&self, score: &[f64], cutoff: f64) -> (Vec<bool>, usize) {
        let mut visited = vec![false; self.safe.len()];
        if score[self.centre] > cutoff {
            return (visited, 0);
        }
        visited[self.centre] = true;
        let mut stack = vec![self.centre];
        let mut count = 0;
        while let Some(i) = stack.pop() {
            count += 1;
            for j in self.neighbours(i, &HEX) {
                if !visited[j] && self.safe[j] && score[j] <= cutoff {
                    visited[j] = true;
                    stack.push(j);
                }
            }
        }
        (visited, count)
    }

    fn contour(&self, score: &[f64], target: usize, single: bool) -> Option<Vec<bool>> {
        let values = score
            .iter()
            .zip(&self.safe)
            .filter_map(|(&value, &safe)| safe.then_some(value));
        let mut low = values.clone().fold(f64::INFINITY, f64::min) - 1.0;
        let mut high = values.fold(f64::NEG_INFINITY, f64::max);
        let mut below = vec![false; self.safe.len()];
        let mut count_below = 0;
        for step in 0..17 {
            let midpoint = (low + high) * 0.5;
            let cutoff = if single {
                f64::from(midpoint as f32)
            } else {
                midpoint
            };
            let (visited, count) = self.component(score, cutoff);
            if count == target && step == 16 {
                return Some(visited);
            }
            if count < target {
                (below, count_below) = (visited, count);
                low = midpoint;
            } else {
                high = midpoint;
            }
        }
        if count_below == 0 {
            below[self.centre] = true;
            count_below = 1;
        }
        let mut queued = below.clone();
        let mut queue = BinaryHeap::new();
        let add_neighbours = |i, queued: &mut [bool], queue: &mut BinaryHeap<_>| {
            for j in self.neighbours(i, &HEX) {
                if self.safe[j] && !queued[j] {
                    queued[j] = true;
                    queue.push(QueueCell(score[j], j));
                }
            }
        };
        for (i, &active) in below.iter().enumerate() {
            if active {
                add_neighbours(i, &mut queued, &mut queue);
            }
        }
        for _ in count_below..target {
            let QueueCell(_, i) = queue.pop()?;
            below[i] = true;
            add_neighbours(i, &mut queued, &mut queue);
        }
        Some(below)
    }

    fn arrival(&self, score: &[f64], radius: f64) -> Vec<f64> {
        const STEPS: [(i32, i32); 8] = [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ];
        let mut distances = vec![f64::INFINITY; self.safe.len()];
        distances[self.centre] = 0.0;
        let mut queue = BinaryHeap::from([QueueCell(0.0, self.centre)]);
        while let Some(QueueCell(value, i)) = queue.pop() {
            if value != distances[i] {
                continue;
            }
            for j in self.neighbours(i, &STEPS) {
                if !self.safe[j] {
                    continue;
                }
                let step = if i % self.width == j % self.width || i / self.width == j / self.width {
                    1.0
                } else {
                    std::f64::consts::SQRT_2
                };
                let cost = (step + 2.0 * (score[j] - score[i])).max(step * 0.45) as f32;
                let proposed = value + f64::from(cost);
                if proposed < distances[j] {
                    distances[j] = proposed;
                    queue.push(QueueCell(proposed, j));
                }
            }
        }
        let outside = distances
            .iter()
            .copied()
            .filter(|v| v.is_finite())
            .fold(0.0, f64::max)
            + radius;
        distances
            .into_iter()
            .map(|v| {
                f64::from(if v.is_finite() {
                    v as f32
                } else {
                    outside as f32
                })
            })
            .collect()
    }
}

fn contour(
    labels: &mut [u8],
    safe: &[u8],
    side: usize,
    (cx, cy): Centre,
    label: u8,
    target: usize,
    seed: u32,
    kind: IslandKind,
) -> bool {
    if safe[cy * side + cx] != label {
        return false;
    }
    let mut limits = (side, side, 0, 0);
    let mut count = 0;
    for (i, &owner) in safe.iter().enumerate() {
        if owner == label {
            let (x, y) = (i % side, i / side);
            limits = (
                limits.0.min(x),
                limits.1.min(y),
                limits.2.max(x),
                limits.3.max(y),
            );
            count += 1;
        }
    }
    if (count as f64) < target as f64 * 1.04 {
        return false;
    }
    let (x0, y0, x1, y1) = limits;
    let (width, height) = (x1 - x0 + 1, y1 - y0 + 1);
    let mask: Vec<_> = (y0..=y1)
        .flat_map(|y| (x0..=x1).map(move |x| safe[y * side + x] == label))
        .collect();
    let domain = Domain {
        width,
        height,
        safe: mask,
        centre: (cy - y0) * width + cx - x0,
    };
    let radius = (target as f64 / std::f64::consts::PI).sqrt();
    let rolling = kind == IslandKind::Individual;
    let team = kind == IslandKind::Teams;
    let coast = if rolling {
        midpoint_signal(width, height, radius * 0.7, seed)
    } else {
        let raw: Vec<_> = octave_signal(width, height, radius * 0.7, seed)
            .into_iter()
            .map(f64::from)
            .collect();
        gaussian(&raw, width, height, 0.65, true)
            .into_iter()
            .map(|v| v as f32)
            .collect()
    };
    let coast64: Vec<_> = coast.iter().copied().map(f64::from).collect();
    let blur = gaussian(&coast64, width, height, 3.0, true);
    let fine: Vec<_> = coast.iter().zip(blur).map(|(&c, b)| c - b as f32).collect();
    let squares = fine
        .iter()
        .zip(&domain.safe)
        .filter_map(|(&value, &inside)| inside.then_some(value * value));
    let total = if kind == IslandKind::IndividualSimplex {
        sum_f32(&squares.collect::<Vec<_>>())
    } else {
        squares.sum::<f32>()
    };
    let deviation = (total / count as f32).sqrt();
    let detail: Vec<_> = fine
        .iter()
        .map(|&v| {
            if deviation < 1e-6 {
                0.0
            } else {
                (v / deviation).tanh()
            }
        })
        .collect();
    let padded = width + 2;
    let depth = squared_grid_distances(padded, height + 2, |i| {
        let (x, y) = (i % padded, i / padded);
        x == 0
            || x == width + 1
            || y == 0
            || y == height + 1
            || !domain.safe[(y - 1) * width + x - 1]
    });
    let approach = (radius * 0.22).max(6.0);
    let mut score = Vec::with_capacity(width * height);
    for y in 0..height {
        for x in 0..width {
            let i = y * width + x;
            let distance = f64::from(
                (x as f32 + x0 as f32 - cx as f32).hypot(y as f32 + y0 as f32 - cy as f32),
            );
            let core = ((distance - radius * 0.5) / (radius * 0.5)).clamp(0.0, 1.0);
            let free = f64::from((depth[(y + 1) * padded + x + 1] as f64).sqrt() as f32);
            let shift = f64::from(if rolling {
                2.5 * detail[i]
            } else {
                2.0 * detail[i]
            });
            let guard = (free + shift * (approach / (free + approach)).powi(2)).max(1.0);
            score.push(
                distance - radius * 1.6 * f64::from(coast[i]) * core
                    + approach.powi(2) / (guard + 1.0),
            );
        }
    }
    if team {
        score = domain.arrival(&score, radius);
    }
    let broad = gaussian(&score, width, height, 2.0, team);
    for y in 0..height {
        for x in 0..width {
            let i = y * width + x;
            let (left, right) = (x.saturating_sub(1), (x + 1).min(width - 1));
            let (top, bottom) = (y.saturating_sub(1), (y + 1).min(height - 1));
            let dx = (broad[y * width + right] - broad[y * width + left]) / (right - left) as f64;
            let dy = (broad[bottom * width + x] - broad[top * width + x]) / (bottom - top) as f64;
            if !team {
                let weight = if rolling { 1.5 } else { 1.1 };
                score[i] -= f64::from(weight * detail[i]) * dx.hypot(dy);
            } else {
                score[i] =
                    f64::from(score[i] as f32 - 1.1 * detail[i] * (dx as f32).hypot(dy as f32));
            }
        }
    }
    let Some(mask) = domain.contour(&score, target, team) else {
        return false;
    };
    for (i, keep) in mask.into_iter().enumerate() {
        if keep {
            labels[(i / width + y0) * side + i % width + x0] = label;
        }
    }
    true
}
