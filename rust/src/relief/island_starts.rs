//! Dedicated departure selection on a labelled island map.

use super::{
    player_starts::{
        candidates, distance_squared, hex_distance, index, mountain, validate_input, PlayerStarts,
        Point, HEX, MIN_SPACING,
    },
    seed_stream::SeedStream,
    IslandKind, StartArea, StartError,
};
use std::{cmp::Reverse, collections::VecDeque};

const FOOTPRINT: [Point; 33] = [
    (-2, -3),
    (-1, -3),
    (0, -3),
    (-2, -2),
    (-1, -2),
    (0, -2),
    (1, -2),
    (-2, -1),
    (-1, -1),
    (0, -1),
    (1, -1),
    (2, -1),
    (-2, 0),
    (-1, 0),
    (0, 0),
    (1, 0),
    (2, 0),
    (3, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
    (2, 1),
    (3, 1),
    (0, 2),
    (1, 2),
    (2, 2),
    (3, 2),
    (4, 2),
    (1, 3),
    (2, 3),
    (3, 3),
    (2, 4),
    (3, 4),
];

#[derive(Clone, Copy)]
struct Site {
    point: Point,
    geography: (Reverse<bool>, Reverse<i32>, Reverse<i32>, i32),
    features: (i32, i32),
}

pub struct IslandStarts {
    pub players: PlayerStarts,
    pub candidates_by_island: Vec<usize>,
}

pub(super) fn distance_field(
    side: usize,
    seed: impl Fn(usize) -> bool,
    limit: i32,
) -> Option<Vec<i32>> {
    let mut distance = vec![32767; side * side];
    let mut pending = VecDeque::new();
    for (i, d) in distance.iter_mut().enumerate() {
        if seed(i) {
            *d = 0;
            pending.push_back(i);
        }
    }
    if pending.is_empty() {
        return None;
    }
    while let Some(i) = pending.pop_front() {
        let next = distance[i] + 1;
        if next > limit {
            continue;
        }
        let (x, y) = ((i % side) as i32, (i / side) as i32);
        for (dx, dy) in HEX {
            if let Some(j) = index(side, x + dx, y + dy) {
                if distance[j] == 32767 {
                    distance[j] = next;
                    pending.push_back(j);
                }
            }
        }
    }
    Some(distance)
}

fn nearest(point: Point, others: &[Point]) -> i32 {
    others
        .iter()
        .map(|&other| distance_squared(point, other))
        .min()
        .unwrap_or(i32::MAX)
}

fn ordered<K: Ord>(sites: &[Site], rng: &mut SeedStream, key: impl Fn(&Site) -> K) -> Vec<usize> {
    let mut order: Vec<_> = (0..sites.len()).collect();
    order.sort_by_key(|&i| key(&sites[i]));
    if let Some(&first) = order.first() {
        let first_key = key(&sites[first]);
        let tied = order
            .iter()
            .take_while(|&&i| key(&sites[i]) == first_key)
            .count();
        order.swap(0, rng.below(tied));
    }
    order
}

fn separate(mut remaining: Vec<(usize, Vec<Point>)>, chosen: &mut [Option<Point>]) -> bool {
    if remaining.is_empty() {
        return true;
    }
    let i = (0..remaining.len())
        .min_by_key(|&i| (remaining[i].1.len(), remaining[i].0))
        .unwrap();
    let (slot, domain) = remaining.swap_remove(i);
    for point in domain {
        let filtered: Vec<_> = remaining
            .iter()
            .map(|(slot, choices)| {
                (
                    *slot,
                    choices
                        .iter()
                        .copied()
                        .filter(|&p| distance_squared(p, point) >= MIN_SPACING.pow(2))
                        .collect::<Vec<_>>(),
                )
            })
            .collect();
        if filtered.iter().any(|(_, options)| options.is_empty()) {
            continue;
        }
        if separate(filtered, chosen) {
            chosen[slot] = Some(point);
            return true;
        }
    }
    false
}

fn solo_assign(domains: &[Vec<Point>], slots: &[Vec<usize>], players: usize) -> Vec<Option<Point>> {
    let mut assigned = vec![None; players];
    let mut active: Vec<_> = domains
        .iter()
        .enumerate()
        .filter(|(_, d)| !d.is_empty())
        .map(|(i, domain)| (slots[i][0], domain.clone()))
        .collect();
    if separate(active.clone(), &mut assigned) {
        return assigned;
    }
    active.sort_by_key(|(slot, choices)| (choices.len(), *slot));
    let mut occupied = Vec::new();
    for (slot, choices) in active {
        if let Some(point) = choices
            .into_iter()
            .find(|&p| nearest(p, &occupied) >= MIN_SPACING.pow(2))
        {
            occupied.push(point);
            assigned[slot] = Some(point);
        }
    }
    assigned
}

fn compact(sites: &[Site], across: &[Point], count: usize) -> Vec<usize> {
    let mut picked = Vec::new();
    let mut occupied = across.to_vec();
    for _ in 0..count {
        let best = sites
            .iter()
            .enumerate()
            .filter_map(|(i, site)| {
                let d = nearest(site.point, &occupied);
                (d >= MIN_SPACING.pow(2)).then_some((site.features, d, i))
            })
            .min();
        let Some((_, _, i)) = best else {
            break;
        };
        picked.push(i);
        occupied.push(sites[i].point);
    }
    picked
}

fn feature_bounds(sites: &[Site], selected: &[usize]) -> (i32, i32) {
    selected
        .iter()
        .map(|&i| sites[i].features)
        .fold((0, 0), |(worst, total), (a, b)| {
            (worst.max(a), total.max(b))
        })
}

fn resource_and_spacing(
    sites: &[Site],
    across: &[Point],
    count: usize,
    preferred: f64,
) -> Vec<usize> {
    let mut picked = Vec::new();
    let mut occupied = across.to_vec();
    for _ in 0..count {
        let allowed: Vec<_> = sites
            .iter()
            .enumerate()
            .filter_map(|(i, site)| {
                let d = nearest(site.point, &occupied);
                (d >= MIN_SPACING.pow(2)).then_some((i, d))
            })
            .collect();
        let Some((worst, total)) = allowed.iter().map(|&(i, _)| sites[i].features).min() else {
            break;
        };
        let credit = |d: i32| f64::from(d).min(preferred * preferred);
        let best = allowed
            .into_iter()
            .filter(|&(i, _)| sites[i].features.0 <= worst + 8 && sites[i].features.1 <= total + 12)
            .min_by(|&(i, d), &(j, e)| {
                credit(e)
                    .total_cmp(&credit(d))
                    .then_with(|| (sites[i].features, d, i).cmp(&(sites[j].features, e, j)))
            });
        let Some((i, _)) = best else {
            break;
        };
        picked.push(i);
        occupied.push(sites[i].point);
    }
    picked
}

fn refine(
    sites: &[Site],
    selected: &mut [usize],
    reference: &[usize],
    across: &[Point],
    preferred: f64,
) {
    if selected.len() < 2 {
        return;
    }
    let (worst, total) = feature_bounds(sites, reference);
    let pool: Vec<_> = sites
        .iter()
        .enumerate()
        .filter(|&(_, site)| {
            site.features.0 <= worst + 8
                && site.features.1 <= total + 12
                && nearest(site.point, across) >= MIN_SPACING.pow(2)
        })
        .collect();
    for _ in 0..4 {
        let mut order: Vec<_> = (0..selected.len()).collect();
        order.sort_by_key(|&slot| {
            let i = selected[slot];
            selected
                .iter()
                .copied()
                .filter(|&j| j != i)
                .map(|j| distance_squared(sites[i].point, sites[j].point))
                .min()
                .unwrap()
        });
        let mut moved = false;
        for slot in order {
            let penalty = |p: Point| {
                selected
                    .iter()
                    .enumerate()
                    .filter(|&(i, _)| i != slot)
                    .map(|(_, &j)| {
                        let distance = f64::from(distance_squared(p, sites[j].point)).sqrt();
                        (1.0 - distance / preferred).max(0.0).powi(2)
                    })
                    .sum::<f64>()
            };
            let old = penalty(sites[selected[slot]].point);
            if old <= 1e-12 {
                continue;
            }
            let best = pool
                .iter()
                .filter(|&(_, site)| {
                    selected.iter().enumerate().all(|(i, &j)| {
                        i == slot
                            || distance_squared(site.point, sites[j].point) >= MIN_SPACING.pow(2)
                    })
                })
                .map(|&(i, site)| (penalty(site.point), site.features, i))
                .min_by(|a, b| {
                    a.0.total_cmp(&b.0)
                        .then_with(|| (a.1, a.2).cmp(&(b.1, b.2)))
                });
            if let Some((value, _, i)) = best {
                if value < old - 1e-12 {
                    selected[slot] = i;
                    moved = true;
                }
            }
        }
        if !moved {
            break;
        }
    }
}

fn team_assign(
    sites: &[Site],
    legacy: &[Point],
    across: &[Point],
    count: usize,
    area: usize,
) -> Vec<Point> {
    let preferred = (0.65 * (area as f64 / count as f64).sqrt()).clamp(65.0, 130.0);
    let compact = compact(sites, across, count);
    let mut indices = resource_and_spacing(sites, across, count, preferred);
    if compact.len() == count {
        let (a, b) = feature_bounds(sites, &indices);
        let (c, d) = feature_bounds(sites, &compact);
        if indices.len() < count || a > c + 8 || b > d + 12 {
            indices.clone_from(&compact);
        }
    }
    if indices.len() == count {
        let reference = if compact.len() == count {
            compact
        } else {
            indices.clone()
        };
        refine(sites, &mut indices, &reference, across, preferred);
        return indices.into_iter().map(|i| sites[i].point).collect();
    }
    let mut local = Vec::new();
    for _ in 0..count {
        let mut best = None;
        let mut high = -1;
        for &point in legacy {
            let local_spacing = nearest(point, &local);
            if local_spacing >= MIN_SPACING.pow(2)
                && nearest(point, across) >= MIN_SPACING.pow(2)
                && local_spacing > high
            {
                best = Some(point);
                high = local_spacing;
            }
        }
        let Some(point) = best else {
            break;
        };
        local.push(point);
    }
    local
}

/// Select using the Area and source labels at the R4 departure stage.
pub fn select_island_starts(
    area: &StartArea,
    labels: &[u8],
    player_labels: &[u8],
    kind: IslandKind,
    seed: u32,
) -> Result<IslandStarts, StartError> {
    select_in_stream(area, labels, player_labels, kind, seed, "starts_bridge")
}

pub(super) fn select_in_stream(
    area: &StartArea,
    labels: &[u8],
    player_labels: &[u8],
    kind: IslandKind,
    seed: u32,
    stream: &str,
) -> Result<IslandStarts, StartError> {
    let players = player_labels.len();
    validate_input(area, players)?;
    if labels.len() != area.side * area.side {
        return Err(StartError::Area);
    }
    let count = usize::from(*player_labels.iter().max().unwrap());
    if count == 0
        || count > players
        || player_labels.contains(&0)
        || labels.iter().any(|&v| usize::from(v) > count)
    {
        return Err(StartError::Slots);
    }
    let mut members = vec![Vec::new(); count];
    for (slot, &label) in player_labels.iter().enumerate() {
        members[usize::from(label - 1)].push(slot);
    }
    if members.iter().any(Vec::is_empty) || (kind != IslandKind::Teams && count != players) {
        return Err(StartError::Slots);
    }
    let side = area.side;
    let at = |(x, y): Point| y as usize * side + x as usize;
    let clear = 12.max(side / 52);
    let margin = (clear + 8).max(side / 18) as i32;
    let inner = margin..side as i32 - margin;
    let object = distance_field(side, |i| area.objects[i] != 0, clear as i32);
    let terrain = distance_field(side, |i| area.terrain[i] != 16, 8);
    let mut sum = vec![(0u64, 0u64, 0u64); count];
    for (i, &label) in labels.iter().enumerate() {
        if label != 0 {
            let slot = &mut sum[usize::from(label - 1)];
            slot.0 += (i % side) as u64;
            slot.1 += (i / side) as u64;
            slot.2 += 1;
        }
    }
    let mut domains = vec![Vec::new(); count];
    for (x, y) in candidates(area) {
        let label = labels[at((x, y))];
        if label != 0
            && FOOTPRINT
                .iter()
                .all(|&(dx, dy)| labels[at((x + dx, y + dy))] == label)
        {
            domains[usize::from(label - 1)].push((x, y));
        }
    }

    let mut rng = SeedStream::new(seed, stream);
    let mut selected = vec![None; players];
    let mut occupied = Vec::new();
    let mut singles = vec![Vec::new(); count];
    let candidates_by_island: Vec<_> = domains.iter().map(Vec::len).collect();
    for (i, points) in domains.iter().enumerate() {
        if points.is_empty() {
            continue;
        }
        let (sx, sy, area_size) = sum[i];
        let centre = (
            (sx as f64 / area_size as f64).round_ties_even() as i32,
            (sy as f64 / area_size as f64).round_ties_even() as i32,
        );
        let label = (i + 1) as u8;
        let (mountains, rivers) = if kind == IslandKind::Teams {
            (
                distance_field(
                    side,
                    |j| labels[j] == label && mountain(area.terrain[j]),
                    i32::MAX,
                ),
                distance_field(
                    side,
                    |j| labels[j] == label && matches!(area.terrain[j], 96..=99),
                    i32::MAX,
                ),
            )
        } else {
            (None, None)
        };
        let sites: Vec<_> = points
            .iter()
            .map(|&(x, y)| {
                let cell = at((x, y));
                let clearance = terrain
                    .as_ref()
                    .map_or(8, |d| ((d[cell] - 1) / 2 * 2).clamp(0, 8));
                let mountain = mountains.as_ref().map_or(0, |d| d[cell]);
                let river = rivers.as_ref().map_or(0, |d| d[cell]);
                Site {
                    point: (x, y),
                    features: (mountain.max(river), mountain + river),
                    geography: (
                        Reverse(inner.contains(&x) && inner.contains(&y)),
                        Reverse(clearance),
                        Reverse(object.as_ref().map_or(-1, |d| d[cell])),
                        hex_distance((x, y), centre),
                    ),
                }
            })
            .collect();
        let legacy = ordered(&sites, &mut rng, |site| site.geography);
        if kind != IslandKind::Teams {
            singles[i] = legacy.into_iter().map(|j| sites[j].point).collect();
            continue;
        }
        let feature = ordered(&sites, &mut rng, |site| (site.features, site.geography));
        if count == players {
            singles[i] = feature.into_iter().map(|j| sites[j].point).collect();
        } else {
            let legacy: Vec<_> = legacy.into_iter().map(|j| sites[j].point).collect();
            let ranked: Vec<_> = feature.into_iter().map(|j| Site { ..sites[j] }).collect();
            let picked = team_assign(
                &ranked,
                &legacy,
                &occupied,
                members[i].len(),
                area_size as usize,
            );
            for (&slot, point) in members[i].iter().zip(picked) {
                selected[slot] = Some(point);
                occupied.push(point);
            }
        }
    }
    if count == players {
        selected = solo_assign(&singles, &members, players);
    }
    let valid_candidates = candidates_by_island.iter().sum();
    Ok(IslandStarts {
        players: PlayerStarts {
            positions: selected
                .into_iter()
                .map(|p| p.map(|(x, y)| (x as u32, y as u32)))
                .collect(),
            valid_candidates,
            scored_candidates: valid_candidates,
        },
        candidates_by_island,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labelled_departures_match_r4_and_keep_missing_slot_numbers() {
        let side = 192;
        let mut labels = vec![0; side * side];
        let mut bytes = vec![0; side * side * 6];
        for y in 0..side {
            for x in 0..side {
                let i = y * side + x;
                let label = if (25..80).contains(&y) && (22..72).contains(&x) {
                    1
                } else if (22..79).contains(&y) && (114..174).contains(&x) {
                    2
                } else if (120..163).contains(&y) && (37..157).contains(&x) {
                    3
                } else {
                    0
                };
                labels[i] = label;
                bytes[6 * i] = if label > 0 { 40 } else { 0 };
                bytes[6 * i + 1] = if label > 0 { 16 } else { 0 };
                bytes[6 * i + 3] = 255;
            }
        }
        let mut individual = bytes.clone();
        for (i, &label) in labels.iter().enumerate() {
            if label == 2 {
                individual[i * 6 + 1] = 0;
            }
        }
        let area = StartArea::from_interleaved(side, &individual).unwrap();
        let result =
            select_island_starts(&area, &labels, &[1, 2, 3], IslandKind::Individual, 42).unwrap();
        assert_eq!(
            result.players.positions,
            [Some((46, 52)), None, Some((96, 141))]
        );
        assert_eq!(result.candidates_by_island, [1927, 0, 3885]);

        for y in 28..34 {
            for x in 25..48 {
                bytes[(y * side + x) * 6 + 1] = 32;
            }
        }
        for y in 70..77 {
            for x in 23..48 {
                bytes[(y * side + x) * 6 + 1] = 96;
            }
        }
        let area = StartArea::from_interleaved(side, &bytes).unwrap();
        let result =
            select_island_starts(&area, &labels, &[1, 2, 1, 3], IslandKind::Teams, 42).unwrap();
        assert_eq!(
            result.players.positions,
            [Some((46, 52)), Some((119, 52)), None, Some((119, 124))]
        );
        assert_eq!(result.candidates_by_island, [1443, 2499, 3885]);
    }
}
