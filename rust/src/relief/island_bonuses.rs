//! The native mini-swamp package enabled for R4 island presets.

use std::collections::VecDeque;

use super::{
    player_starts::{hex_distance, index, Point, HEX},
    python_random::PythonRandom,
    surface::swamp_footprint_field,
};

const GRASS: u8 = 0x10;
const SWAMP_RIM: u8 = 0x15;
const SWAMP_SLOPE: u8 = 0x51;
const SWAMP: u8 = 0x50;
const RADIUS: i32 = 2;
const TECHNICAL_CLEAR: i32 = 10;
const TERRITORY_RADIUS: i32 = 34;

const fn is_swamp(id: u8) -> bool {
    matches!(id, SWAMP_RIM | SWAMP_SLOPE | SWAMP)
}

fn neighbours(side: usize, i: usize) -> impl Iterator<Item = usize> {
    let (x, y) = ((i % side) as i32, (i / side) as i32);
    HEX.into_iter()
        .filter_map(move |(dx, dy)| index(side, x + dx, y + dy))
}

pub(super) fn components(side: usize, mask: &[bool], mut visit: impl FnMut(&mut Vec<usize>)) {
    let mut seen: Vec<_> = mask.iter().map(|&member| !member).collect();
    let mut cells = Vec::new();
    for i in 0..mask.len() {
        if seen[i] {
            continue;
        }
        seen[i] = true;
        cells.push(i);
        let mut cursor = 0;
        while cursor < cells.len() {
            for j in neighbours(side, cells[cursor]) {
                if !seen[j] {
                    seen[j] = true;
                    cells.push(j);
                }
            }
            cursor += 1;
        }
        visit(&mut cells);
        cells.clear();
    }
}

fn native_footprint(rng: &mut PythonRandom) -> Vec<Point> {
    let mut complete = Vec::new();
    let mut clipped = Vec::new();
    let mut clipped_score = (0, 0);
    for _ in 0..16 {
        let field = swamp_footprint_field(1 + rng.below(u32::MAX - 1));
        let mask: Vec<_> = field.ids.iter().map(|&id| is_swamp(id)).collect();
        components(field.side, &mask, |cells| {
            let count = cells.len();
            let x = cells.iter().map(|i| i % field.side).sum::<usize>();
            let y = cells.iter().map(|i| i / field.side).sum::<usize>();
            let cx = (x as f64 / count as f64).round_ties_even() as i32;
            let cy = (y as f64 / count as f64).round_ties_even() as i32;
            let points: Vec<_> = cells
                .iter()
                .map(|&i| ((i % field.side) as i32 - cx, (i / field.side) as i32 - cy))
                .filter(|&p| hex_distance(p, (0, 0)) <= RADIUS)
                .collect();
            if points.len() == count && count > complete.len() {
                complete = points;
            } else if (points.len(), count) > clipped_score {
                clipped_score = (points.len(), count);
                clipped = points;
            }
        });
    }
    if complete.is_empty() {
        clipped
    } else {
        complete
    }
}

pub(super) fn paint(
    side: usize,
    terrain: &mut [u8],
    positions: &[Option<(u32, u32)>],
    nations: &[u8],
    seed: u32,
) -> (Vec<bool>, Vec<usize>) {
    paint_with_rng(
        side,
        terrain,
        positions,
        nations,
        &mut PythonRandom::new(seed, "legacy_custom_start_bonuses"),
    )
}

pub(super) fn paint_with_rng(
    side: usize,
    terrain: &mut [u8],
    positions: &[Option<(u32, u32)>],
    nations: &[u8],
    rng: &mut PythonRandom,
) -> (Vec<bool>, Vec<usize>) {
    let mut reservation = vec![false; terrain.len()];
    let mut counts = vec![0; positions.len()];
    let mut technical = reservation.clone();
    let mut land = vec![0; terrain.len()];
    let mut label = 0;
    components(
        side,
        &terrain.iter().map(|&id| id > 7).collect::<Vec<_>>(),
        |cells| {
            label += 1;
            for &i in cells.iter() {
                land[i] = label;
            }
        },
    );
    let pos = |(x, y): (u32, u32)| (x as i32, y as i32);
    for point in positions.iter().flatten().copied().map(pos) {
        for (_, i) in disc(side, point, TECHNICAL_CLEAR) {
            technical[i] = true;
        }
    }

    for (slot, &point) in positions.iter().enumerate() {
        let Some(point) = point.map(pos) else {
            continue;
        };
        if !matches!(nations[slot], 2 | 255) {
            continue;
        }
        let mass = land[point.1 as usize * side + point.0 as usize];
        let offsets = native_footprint(rng);
        let legal =
            |i: usize| land[i] == mass && terrain[i] == GRASS && !technical[i] && !reservation[i];
        let clean_halo = |i: usize| {
            let adjacent = neighbours(side, i);
            neighbours(side, i).count() == 6 && adjacent.into_iter().all(legal)
        };
        let mut centres = Vec::new();
        for r in TERRITORY_RADIUS - 2..=TERRITORY_RADIUS + 2 {
            centres.extend(
                disc(side, point, r)
                    .filter_map(|(p, i)| (hex_distance(point, p) == r && legal(i)).then_some(p)),
            );
        }
        rng.shuffle(&mut centres);

        let complete_patch = |radius| {
            let limit = offsets
                .iter()
                .filter(|&&p| hex_distance(p, (0, 0)) <= radius)
                .count();
            centres.iter().find_map(|&(cx, cy)| {
                let cells: Vec<_> = offsets
                    .iter()
                    .filter(|&&p| hex_distance(p, (0, 0)) <= radius)
                    .filter_map(|&(dx, dy)| index(side, cx + dx, cy + dy))
                    .filter(|&i| legal(i) && clean_halo(i))
                    .collect();
                (limit != 0 && cells.len() == limit).then_some(cells)
            })
        };
        let patch = complete_patch(RADIUS)
            .or_else(|| partial_patch(side, &centres, &offsets, legal, clean_halo))
            .or_else(|| complete_patch(1))
            .unwrap_or_default();
        counts[slot] = patch.len();
        for i in patch {
            terrain[i] = SWAMP_RIM;
            reservation[i] = true;
        }
    }
    // Before the global families, rebuilt swamp depths and their grass rims
    // are reserved from later passes.
    let mut depth = vec![0; terrain.len()];
    let mut queue = VecDeque::new();
    for i in 0..terrain.len() {
        if reservation[i] && neighbours(side, i).filter(|&j| reservation[j]).count() < 6 {
            depth[i] = 1;
            queue.push_back(i);
        }
    }
    while let Some(i) = queue.pop_front() {
        for j in neighbours(side, i) {
            if reservation[j] && depth[j] == 0 {
                depth[j] = depth[i] + 1;
                queue.push_back(j);
            }
        }
    }
    for i in 0..terrain.len() {
        match depth[i] {
            0 if terrain[i] == GRASS && neighbours(side, i).any(|j| depth[j] != 0) => {
                reservation[i] = true;
            }
            0 => {}
            1 => terrain[i] = SWAMP_RIM,
            2 => terrain[i] = SWAMP_SLOPE,
            _ => terrain[i] = SWAMP,
        }
    }
    (reservation, counts)
}

fn disc(side: usize, (x, y): Point, radius: i32) -> impl Iterator<Item = (Point, usize)> {
    let edge = side as i32 - 1;
    ((y - radius).max(0)..=(y + radius).min(edge)).flat_map(move |py| {
        ((x - radius).max(0)..=(x + radius).min(edge)).filter_map(move |px| {
            (hex_distance((x, y), (px, py)) <= radius)
                .then_some(((px, py), py as usize * side + px as usize))
        })
    })
}

fn partial_patch(
    side: usize,
    centres: &[Point],
    offsets: &[Point],
    legal: impl Fn(usize) -> bool,
    clean_halo: impl Fn(usize) -> bool,
) -> Option<Vec<usize>> {
    let mut best = Vec::new();
    for &(cx, cy) in centres {
        let mut unvisited: Vec<_> = offsets
            .iter()
            .filter_map(|&(dx, dy)| index(side, cx + dx, cy + dy))
            .filter(|&i| legal(i))
            .collect();
        while let Some(first) = unvisited.pop() {
            let mut component = vec![first];
            let mut cursor = 0;
            while cursor < component.len() {
                for j in neighbours(side, component[cursor]) {
                    if let Some(k) = unvisited.iter().position(|&i| i == j) {
                        component.push(unvisited.swap_remove(k));
                    }
                }
                cursor += 1;
            }
            component.retain(|&i| clean_halo(i));
            if component.len() > best.len() {
                best = component;
            }
        }
    }
    (!best.is_empty()).then_some(best)
}
