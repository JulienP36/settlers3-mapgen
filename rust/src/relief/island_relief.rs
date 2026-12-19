//! Local island heights, including lake basins and fixed-scale plain detail.

use super::{
    finish::relax,
    island_lakes::carve_lakes,
    island_noise::{midpoint_points, octave_points, simplex, sum_f32},
    island_starts::distance_field,
    player_starts::{index, HEX},
    seed_stream::SeedStream,
    Geography, IslandGeometry, IslandKind, ReliefError, RiverProfile,
};
use std::fmt;

#[derive(Debug)]
pub enum IslandReliefError {
    Relaxation(ReliefError),
    RiverRoute(ReliefError),
    Starts(super::StartError),
    InsufficientMountains(Vec<usize>),
    FloodedLand,
}

impl fmt::Display for IslandReliefError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Relaxation(error) | Self::RiverRoute(error) => error.fmt(out),
            Self::Starts(error) => error.fmt(out),
            Self::InsufficientMountains(labels) => {
                write!(out, "Relief montagneux insuffisant sur les îles {labels:?}")
            }
            Self::FloodedLand => write!(out, "La relaxation a noyé une partie du masque d’île"),
        }
    }
}

impl std::error::Error for IslandReliefError {}

pub struct IslandRelief {
    /// One-based island labels after carving inland lakes.
    pub labels: Vec<u8>,
    pub raw: Vec<u8>,
    pub coastal: Vec<u8>,
    pub relaxed: Vec<u8>,
    pub height: Vec<u8>,
    pub lake_counts: Vec<usize>,
    pub lake_cells: Vec<usize>,
    pub attempts: Vec<usize>,
    pub relaxation_passes: usize,
    pub detail_changed_cells: usize,
    pub detail_passes: usize,
}

/// Preset terrain at the R4 departure stage, before start bonuses and content.
pub struct IslandTerrain {
    pub(super) side: usize,
    pub(super) seed: u32,
    pub(super) kind: IslandKind,
    pub(super) player_labels: Vec<u8>,
    pub relief: IslandRelief,
    pub primary: super::ClassifiedTerrain,
    pub rivers: super::RiverTerrain,
    pub(super) require_rivers: bool,
    pub transitions: super::TransitionTerrain,
    pub starts: super::IslandStarts,
}

impl IslandTerrain {
    pub fn generate(geometry: &IslandGeometry) -> Result<Self, IslandReliefError> {
        Self::generate_in_stream(
            geometry,
            "starts_bridge",
            RiverProfile::preset(Geography::Islands(geometry.kind)),
        )
    }

    pub(super) fn generate_in_stream(
        geometry: &IslandGeometry,
        stream: &str,
        profile: RiverProfile,
    ) -> Result<Self, IslandReliefError> {
        let relief = IslandRelief::generate(geometry)?;
        let side = geometry.side();
        let primary = super::classify::island_terrain(
            side,
            &relief.height,
            &relief.labels,
            &geometry.calibration,
        );
        let rivers = super::rivers::route_islands(
            side,
            &relief.height,
            &primary,
            &relief.labels,
            geometry.seed,
            profile,
        )
        .map_err(IslandReliefError::RiverRoute)?;
        let mut transitions = rivers.transitions();
        transitions.prune_disconnected_rivers(side);
        transitions.normalize_ocean_edge(side);
        transitions.prune_disconnected_rivers(side);
        let empty = vec![0; side * side];
        let area = super::StartArea {
            side,
            height: relief.height.clone(),
            terrain: transitions.ids().to_vec(),
            claim: vec![255; empty.len()],
            objects: empty.clone(),
            access: empty.clone(),
            resources: empty,
        };
        let starts = super::island_starts::select_in_stream(
            &area,
            &relief.labels,
            &geometry.player_labels,
            geometry.kind,
            geometry.seed,
            stream,
        )
        .map_err(IslandReliefError::Starts)?;
        Ok(Self {
            side,
            seed: geometry.seed,
            kind: geometry.kind,
            player_labels: geometry.player_labels.clone(),
            relief,
            primary,
            rivers,
            require_rivers: profile.rate_percent > 0.0,
            transitions,
            starts,
        })
    }
}

impl IslandRelief {
    pub fn generate(geometry: &IslandGeometry) -> Result<Self, IslandReliefError> {
        let side = geometry.side();
        let seed = geometry.seed;
        let kind = geometry.kind;
        let count = geometry.calibration.len();
        let mut labels = geometry.labels().to_vec();
        let depth = distance_field(side, |i| labels[i] == 0, i32::MAX).expect("island channel");
        let mut members = vec![Vec::new(); count];
        for (i, &label) in labels.iter().enumerate() {
            if label != 0 {
                members[usize::from(label - 1)].push(i);
            }
        }
        let mut lake_counts = vec![0; count];
        let mut lake_cells = vec![0; count];
        for (island, cells) in members.iter_mut().enumerate() {
            let lake_seed = u64::from(seed) + (island as u64 + 1) * 7919 + 919;
            let (basins, removed) = carve_lakes(side, cells, &depth, lake_seed, kind, &mut labels);
            lake_counts[island] = basins;
            lake_cells[island] = removed;
            if removed != 0 {
                cells.retain(|&i| labels[i] != 0);
            }
        }
        let mut raw = vec![0; labels.len()];
        let mut coastal = raw.clone();
        let mut relaxed = raw.clone();
        let water_terrain = raw.clone();
        let mut attempts = vec![0; count];
        let mut missing: Vec<usize> = (0..count).collect();
        let mut relaxation_passes = 0;
        for attempt in 0..32_u32 {
            for &island in &missing {
                let cells = &members[island];
                let points = local_points(cells, side);
                let depths: Vec<f32> = cells.iter().map(|&i| depth[i] as f32).collect();
                let radius = area_radius(cells.len());
                let team_size = geometry.relief_scale[island].min(8);
                let power = (1.0 - 0.55 * libm::log2(team_size as f64) / libm::log2(20.0)) as f32;
                let maximum_depth = cells.iter().map(|&i| depth[i]).max().unwrap();
                let scale = (0.45 * f64::from(maximum_depth)).max(16.0);
                let ramp_for = |scale| {
                    let by_depth: Vec<_> = (0..=maximum_depth)
                        .map(|d| pow_f32(coastal_ramp(d as f32, scale), power))
                        .collect();
                    cells
                        .iter()
                        .map(|&i| by_depth[depth[i] as usize])
                        .collect::<Vec<_>>()
                };
                let team_scale = if team_size > 1 {
                    scale.min(40.0)
                } else {
                    scale
                };
                let progression = ramp_for(team_scale);
                let shift = if team_scale < scale {
                    let old = ramp_for(scale);
                    let size = cells.len() as f32;
                    let mean_difference = sum_f32(&progression) / size - sum_f32(&old) / size;
                    -170.0 * f64::from(mean_difference.max(0.0))
                } else {
                    0.0
                };
                let wavelength = radius * (0.8 / libm::pow(team_size as f64, 0.45));
                let local_seed = seed.wrapping_add((island as u32 + 1) * 7919 + attempt * 104729);
                let mut signal = signal(
                    kind,
                    &points,
                    wavelength,
                    local_seed.wrapping_add(919),
                    true,
                );
                if team_size >= 4 {
                    add_ridges(&mut signal, &points, radius, local_seed.wrapping_add(1543));
                }
                let amp = f64::from(geometry.calibration[island].amplitude_percent) / 100.0;
                let (centre, deviation) = weighted_stats(&signal, &progression);
                let ceiling = amp * 225.0;
                let source_mean = (147.0 + shift + 48.0 * (45.0 / radius).min(1.0).powi(2)) as f32;
                let level = (ceiling * f64::from(source_mean) / 225.0) as f32;
                let knee = (ceiling * (175.0 / 225.0)) as f32;
                let slope = (amp * 1.5) as f32;
                for (j, &i) in cells.iter().enumerate() {
                    let normalized = (signal[j] - centre) / deviation.max(0.1) * 0.8;
                    let top = level + (ceiling as f32 - level) * libm::tanhf(normalized);
                    let softened = top - 0.32 * (top - knee).max(0.0);
                    let rise = slope * depths[j] * libm::expf(-depths[j] / 24.0);
                    raw[i] = softened.round_ties_even() as i32 as u8;
                    coastal[i] = (softened * progression[j] + rise)
                        .round_ties_even()
                        .max(1.0) as u8;
                }
                attempts[island] = attempt as usize + 1;
            }
            relaxed.copy_from_slice(&coastal);
            relaxation_passes +=
                relax(side, &mut relaxed, &water_terrain).map_err(IslandReliefError::Relaxation)?;
            for (height, &label) in relaxed.iter_mut().zip(&labels) {
                if label == 0 {
                    *height = 0;
                }
            }
            missing.clear();
            for (island, cells) in members.iter().enumerate() {
                let threshold = u16::from(geometry.calibration[island].mountain) + 3;
                if cells
                    .iter()
                    .filter(|&&i| u16::from(relaxed[i]) >= threshold)
                    .take(20)
                    .count()
                    < 20
                {
                    missing.push(island);
                }
            }
            if missing.is_empty() {
                break;
            }
        }
        if !missing.is_empty() {
            return Err(IslandReliefError::InsufficientMountains(
                missing.into_iter().map(|island| island + 1).collect(),
            ));
        }
        if relaxed
            .iter()
            .zip(&labels)
            .any(|(&h, &label)| h == 0 && label != 0)
        {
            return Err(IslandReliefError::FloodedLand);
        }
        let (height, detail_changed_cells, detail_passes) =
            plain_detail(geometry, &labels, &relaxed);
        Ok(Self {
            labels,
            raw,
            coastal,
            relaxed,
            height,
            lake_counts,
            lake_cells,
            attempts,
            relaxation_passes,
            detail_changed_cells,
            detail_passes,
        })
    }
}

pub(super) fn area_radius(cells: usize) -> f64 {
    (cells as f64 / std::f64::consts::PI).sqrt()
}

pub(super) fn local_points(cells: &[usize], side: usize) -> Vec<(usize, usize)> {
    let x0 = cells
        .iter()
        .map(|i| i % side)
        .min()
        .expect("nonempty island");
    let y0 = cells[0] / side;
    cells
        .iter()
        .map(|i| (i % side - x0, i / side - y0))
        .collect()
}

pub(super) fn signal(
    kind: IslandKind,
    points: &[(usize, usize)],
    wavelength: f64,
    seed: u32,
    rounded: bool,
) -> Vec<f32> {
    match kind {
        IslandKind::Individual => midpoint_points(points, wavelength, seed),
        IslandKind::IndividualSimplex | IslandKind::Teams => {
            octave_points(points, wavelength, seed, rounded)
        }
    }
}

// Use the same portable implementation before rounding back to the R4 grid's
// arithmetic precision. System pow/exp implementations differ near byte ties.
fn pow_f32(base: f32, exponent: f32) -> f32 {
    libm::pow(f64::from(base), f64::from(exponent)) as f32
}

fn coastal_ramp(depth: f32, scale: f64) -> f32 {
    let power = pow_f32(depth / scale as f32, 2.4);
    -libm::expm1(-f64::from(power)) as f32
}

fn weighted_stats(signal: &[f32], weights: &[f32]) -> (f32, f32) {
    let weight = sum_f32(weights);
    let mut buffer: Vec<_> = signal.iter().zip(weights).map(|(&s, &w)| s * w).collect();
    let mean = sum_f32(&buffer) / weight;
    for ((value, &s), &w) in buffer.iter_mut().zip(signal).zip(weights) {
        let delta = s - mean;
        *value = delta * delta * w;
    }
    (mean, (sum_f32(&buffer) / weight).sqrt())
}

fn add_ridges(signal: &mut [f32], points: &[(usize, usize)], radius: f64, seed: u32) {
    let cx = points.iter().map(|p| p.0).max().unwrap() as f32 * 0.5;
    let cy = points.iter().map(|p| p.1).max().unwrap() as f32 * 0.5;
    let wavelength = (radius * 0.45).max(28.0) as f32;
    let warp = (radius * 0.9).max(48.0) as f32;
    for (value, &(x, y)) in signal.iter_mut().zip(points) {
        let (dx, dy) = (x as f32 - cx, y as f32 - cy);
        let x = dx / wavelength + 0.10 * simplex(dx / warp, dy / warp, seed.wrapping_add(7919));
        let y = dy / wavelength + 0.10 * simplex(dx / warp, dy / warp, seed.wrapping_add(1543));
        let ridge = |o: u32| {
            let frequency = (1 << o) as f32;
            let s = simplex(
                x * frequency,
                y * frequency,
                (seed ^ 0xa53c9e17).wrapping_add(o.wrapping_mul(0x9e3779b9)),
            );
            let r = 1.0 - (2.0 * s).clamp(-1.0, 1.0).abs();
            r * r
        };
        let mut total = ridge(0);
        let mut weight = (2.0 * total).min(1.0);
        for (octave, amplitude) in [(1, 0.5), (2, 0.25), (3, 0.125)] {
            let weighted = ridge(octave) * weight;
            total += weighted * amplitude;
            weight = (weighted * 2.0).min(1.0);
        }
        *value += 0.28 * (total / 1.875 * 2.0 - 1.0).clamp(-1.0, 1.0);
    }
}

fn fixed_detail(side: usize, seed: u32) -> Vec<f32> {
    let mut rng = SeedStream::from_seed(seed ^ 0x44455441);
    let mut field = vec![0.0; side * side];
    for y in (0..side).step_by(16) {
        for x in (0..side).step_by(16) {
            field[y * side + x] = (rng.below(27) as i32 - 13) as f32;
        }
    }
    for (scale, delta) in [(8, 13), (4, 6), (2, 3), (1, 1)] {
        let step = scale * 2;
        for (dx, dy) in [(0, scale), (scale, 0), (scale, scale)] {
            for y in (0..side).step_by(step) {
                for x in (0..side).step_by(step) {
                    let anchor = field[y * side + x];
                    let opposite = field[(y + dy * 2) % side * side + (x + dx * 2) % side];
                    let noise = rng.below(2 * delta) as i32 - delta as i32;
                    field[(y + dy) * side + x + dx] = (anchor + opposite) * 0.5 + noise as f32;
                }
            }
        }
    }
    field
}

fn plain_detail(
    geometry: &IslandGeometry,
    labels: &[u8],
    baseline: &[u8],
) -> (Vec<u8>, usize, usize) {
    let side = geometry.side();
    let protection = |i: usize| {
        let label = labels[i];
        if label == 0 {
            130
        } else {
            i32::from(geometry.calibration[usize::from(label - 1)].mountain) - 10
        }
    };
    let depth = distance_field(side, |i| labels[i] == 0, i32::MAX).expect("island channel");
    let guard = distance_field(
        side,
        |i| labels[i] == 0 || i32::from(baseline[i]) >= protection(i),
        i32::MAX,
    )
    .expect("island channel");
    let variation = fixed_detail(side, geometry.seed);
    let mut rng = SeedStream::from_seed(geometry.seed ^ 0x434f4153);
    let fraction = |value: i32, range: f64| (f64::from(value) / range).clamp(0.0, 1.0);
    let mut height = baseline.to_vec();
    for i in 0..height.len() {
        let coast = rng.uniform(-1.0, 1.0);
        let margin = protection(i) - i32::from(baseline[i]);
        if labels[i] != 0 && margin > 0 {
            let weight =
                fraction(depth[i] - 1, 4.0) * fraction(margin, 25.0) * fraction(guard[i] - 2, 5.0);
            let coastal = 3.0 * coast * fraction(7 - depth[i], 6.0);
            height[i] = (f64::from(baseline[i]) + 1.5 * weight * f64::from(variation[i]) + coastal)
                .round_ties_even()
                .clamp(1.0, 255.0) as u8;
        }
    }
    // Project affected slopes back towards the baseline simultaneously.
    let mut affected: Vec<_> = (0..height.len())
        .filter(|&i| height[i] != baseline[i])
        .collect();
    let mut pending = Vec::new();
    let mut passes = 0;
    loop {
        for &i in &affected {
            if height[i] == baseline[i] {
                continue;
            }
            let (x, y) = ((i % side) as i32, (i / side) as i32);
            let excess = HEX
                .iter()
                .filter_map(|&(dx, dy)| index(side, x + dx, y + dy))
                .any(|j| {
                    let original = i16::from(baseline[i]) - i16::from(baseline[j]);
                    let delta = i16::from(height[i]) - i16::from(height[j]);
                    delta < original.min(-5) || delta > original.max(5)
                });
            if excess {
                pending.push(i);
            }
        }
        if pending.is_empty() {
            break;
        }
        for &i in &pending {
            height[i] = if height[i] > baseline[i] {
                height[i] - 1
            } else {
                height[i] + 1
            };
        }
        affected.clear();
        // Only a changed endpoint or one of its neighbours can create a violation.
        for &i in &pending {
            affected.push(i);
            let (x, y) = ((i % side) as i32, (i / side) as i32);
            affected.extend(
                HEX.iter()
                    .filter_map(|&(dx, dy)| index(side, x + dx, y + dy)),
            );
        }
        affected.sort_unstable();
        affected.dedup();
        pending.clear();
        passes += 1;
    }
    let changed = height.iter().zip(baseline).filter(|(a, b)| a != b).count();
    (height, changed, passes)
}
