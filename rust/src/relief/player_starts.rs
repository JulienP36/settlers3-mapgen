//! Departure strategies using the editor-safe footprint and native levelling.

use super::{classic_starts::Footprint, seed_stream::SeedStream, StartArea, StartError};

pub(super) type Point = (i32, i32);
pub(super) const HEX: [Point; 6] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1)];
pub(super) const MIN_SPACING: i32 = 50;
pub(super) const START_OFFSETS: [Point; 70] = [
    (0, 0),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-2, 0),
    (-2, -1),
    (-2, -2),
    (-1, -2),
    (0, -2),
    (1, -1),
    (2, 0),
    (2, 1),
    (2, 2),
    (1, 2),
    (0, 2),
    (-1, 2),
    (-2, 1),
    (-3, 0),
    (-3, -1),
    (-3, -2),
    (-3, -3),
    (-2, -3),
    (-1, -3),
    (0, -3),
    (1, -2),
    (2, -1),
    (3, 0),
    (3, 1),
    (3, 2),
    (3, 3),
    (2, 3),
    (1, 3),
    (0, 3),
    (-1, 3),
    (-2, 2),
    (-3, 1),
    (-4, 0),
    (-4, -1),
    (-4, -2),
    (-4, -3),
    (-4, -4),
    (-3, -4),
    (-2, -4),
    (-1, -4),
    (0, -4),
    (1, -3),
    (2, -2),
    (3, -1),
    (4, 0),
    (4, 1),
    (4, 2),
    (4, 3),
    (4, 4),
    (3, 4),
    (2, 4),
    (1, 4),
    (0, 4),
    (-1, 4),
    (-2, 3),
    (-3, 2),
    (-4, 1),
    (-5, 0),
    (-5, -1),
    (-5, -2),
    (-5, -3),
    (-5, -4),
];

pub struct PlayerStarts {
    /// Requested slots in order. Missing slots are explicitly empty.
    pub positions: Vec<Option<(u32, u32)>>,
    pub valid_candidates: usize,
    pub scored_candidates: usize,
}

impl PlayerStarts {
    pub(super) fn new(points: &[Point], players: usize, valid: usize, scored: usize) -> Self {
        let mut positions = vec![None; players];
        for (slot, &(x, y)) in positions.iter_mut().zip(points) {
            *slot = Some((x as u32, y as u32));
        }
        Self {
            positions,
            valid_candidates: valid,
            scored_candidates: scored,
        }
    }
}

pub(super) fn validate_final(area: &StartArea, selection: &PlayerStarts) -> Result<(), StartError> {
    let safe = candidates(area);
    for (slot, &point) in selection.positions.iter().enumerate() {
        if let Some((x, y)) = point {
            if safe
                .binary_search_by_key(&(y as i32, x as i32), |&(px, py)| (py, px))
                .is_err()
            {
                return Err(StartError::FinalClearance { slot });
            }
        }
    }
    Ok(())
}

pub(super) fn index(side: usize, x: i32, y: i32) -> Option<usize> {
    let edge = side as i32;
    ((0..edge).contains(&x) && (0..edge).contains(&y)).then(|| y as usize * side + x as usize)
}

pub(super) fn dilate(mask: &[bool], side: usize, rounds: usize) -> Vec<bool> {
    let mut field = mask.to_vec();
    for _ in 0..rounds {
        let mut next = field.clone();
        for (i, &active) in field.iter().enumerate() {
            if active {
                let (x, y) = ((i % side) as i32, (i / side) as i32);
                for (dx, dy) in HEX {
                    if let Some(p) = index(side, x + dx, y + dy) {
                        next[p] = true;
                    }
                }
            }
        }
        field = next;
    }
    field
}

pub(super) fn validate_input(area: &StartArea, players: usize) -> Result<(), StartError> {
    if area.claim.iter().any(|&claim| claim != 255) {
        return Err(StartError::Area);
    }
    if !(1..=20).contains(&players) {
        return Err(StartError::Slots);
    }
    Ok(())
}

pub(super) fn candidates(area: &StartArea) -> Vec<Point> {
    let side = area.side;
    let stones: Vec<_> = area
        .objects
        .iter()
        .map(|&id| (115..=127).contains(&id))
        .collect();
    let mut occupied = dilate(&stones, side, 1);
    for (cell, &id) in occupied.iter_mut().zip(&area.objects) {
        *cell |= id != 0;
    }
    let occupied = dilate(&occupied, side, 2);
    let clear: Vec<_> = (0..side * side)
        .map(|i| area.terrain[i] == 16 && !occupied[i] && area.access[i] == 0)
        .collect();
    let levels = [0, 2, 3].map(Footprint::new);
    let mut points = Vec::new();
    for y in 15..side as i32 - 15 {
        for x in 15..side as i32 - 15 {
            let at = |x: i32, y: i32| y as usize * side + x as usize;
            let i = at(x, y);
            if clear[i]
                && START_OFFSETS
                    .iter()
                    .all(|&(dx, dy)| clear[at(x + dx, y + dy)])
                && levels.iter().all(|level| level.level_ok(area, i))
            {
                points.push((x, y));
            }
        }
    }
    points
}

pub(super) fn distance_squared((x, y): Point, (px, py): Point) -> i32 {
    (x - px).pow(2) + (y - py).pow(2)
}

pub(super) fn hex_distance((x, y): Point, (px, py): Point) -> i32 {
    let (dx, dy) = (x - px, y - py);
    dx.abs().max(dy.abs()).max((dx - dy).abs())
}

/// R4 Éloignement. Automatic uses this same route on non-island geography.
pub fn select_spacing_starts(
    area: &StartArea,
    seed: u32,
    players: usize,
) -> Result<PlayerStarts, StartError> {
    select_spacing_starts_in_stream(area, seed, players, "starts_bridge")
}

pub(super) fn select_spacing_starts_in_stream(
    area: &StartArea,
    seed: u32,
    players: usize,
    stream: &str,
) -> Result<PlayerStarts, StartError> {
    validate_input(area, players)?;
    let mut rng = SeedStream::new(seed, stream);
    let side = area.side;
    let safe = candidates(area);
    let invalid: Vec<_> = area.terrain.iter().map(|&id| id != 16).collect();
    let nearby = dilate(&invalid, side, 8);
    let technical_clear = 12.max(side / 52);
    let edge = (technical_clear + 8).max(side / 18) as i32;
    let inner = edge..side as i32 - edge;
    let mut points: Vec<_> = safe
        .iter()
        .copied()
        .filter(|&(x, y)| {
            inner.contains(&x) && inner.contains(&y) && !nearby[y as usize * side + x as usize]
        })
        .collect();
    if points.len() < players {
        points = safe;
    }
    let valid = points.len();
    if valid > 16_000 {
        points = rng
            .choice(valid, 16_000)
            .into_iter()
            .map(|i| points[i])
            .collect();
    }

    let mut longest = Vec::new();
    for _ in 0..points.len().min(32) {
        let mut chosen = vec![points[rng.below(points.len())]];
        let mut sq = vec![i32::MAX; points.len()];
        let mut hex = vec![i32::MAX; points.len()];
        while chosen.len() < players {
            let pivot = *chosen.last().unwrap();
            let mut best = None;
            let mut high = -1;
            for (i, &point) in points.iter().enumerate() {
                sq[i] = sq[i].min(distance_squared(point, pivot));
                if sq[i] < MIN_SPACING.pow(2) {
                    continue;
                }
                hex[i] = hex[i].min(hex_distance(point, pivot));
                let score = hex[i] * 1000 + rng.below(1000) as i32;
                if score > high {
                    best = Some(point);
                    high = score;
                }
            }
            let Some(point) = best else {
                break;
            };
            chosen.push(point);
        }
        if chosen.len() > longest.len() {
            longest = chosen;
        }
        if longest.len() == players {
            break;
        }
    }
    Ok(PlayerStarts::new(&longest, players, valid, points.len()))
}
pub(super) fn farthest(
    points: &[Point],
    players: usize,
    first_choices: &[usize],
    minimum: f64,
) -> Vec<Point> {
    let mut longest = Vec::new();
    for &first in first_choices {
        let mut chosen = vec![points[first]];
        let mut distances = vec![i32::MAX; points.len()];
        while chosen.len() < players {
            let pivot = *chosen.last().unwrap();
            let mut best = 0;
            let mut farthest = -1;
            for (i, &point) in points.iter().enumerate() {
                distances[i] = distances[i].min(distance_squared(point, pivot));
                if distances[i] > farthest {
                    farthest = distances[i];
                    best = i;
                }
            }
            if f64::from(farthest) < minimum * minimum {
                break;
            }
            chosen.push(points[best]);
        }
        if chosen.len() > longest.len() {
            longest = chosen;
        }
        if longest.len() == players {
            break;
        }
    }
    longest
}

pub(super) fn components(side: usize, active: impl Fn(usize) -> bool) -> (Vec<usize>, usize) {
    let mut labels = vec![0; side * side];
    let mut count = 0;
    let mut pending = Vec::new();
    for start in 0..side * side {
        if labels[start] != 0 || !active(start) {
            continue;
        }
        count += 1;
        labels[start] = count;
        pending.push(start);
        while let Some(cell) = pending.pop() {
            let (x, y) = ((cell % side) as i32, (cell / side) as i32);
            for (dx, dy) in HEX {
                if let Some(i) = index(side, x + dx, y + dy) {
                    if labels[i] == 0 && active(i) {
                        labels[i] = count;
                        pending.push(i);
                    }
                }
            }
        }
    }
    (labels, count)
}

pub(super) fn mountain(id: u8) -> bool {
    matches!(id, 0x11 | 0x20..=0x23 | 0x80 | 0x81)
}
