//! Resource placement for the built-in Legacy island profile.
//! The active mini-swamp package routes the R4 preset through its semantic
//! Legacy deposits and uniform fish distribution.

use super::{
    player_starts::{hex_distance, Point},
    seed_stream::SeedStream,
};

const FAMILIES: [u8; 5] = [0x10, 0x20, 0x30, 0x40, 0x50];
const SHARES: [f64; 5] = [
    50.14668457514492,
    21.564399830340733,
    14.428106885338613,
    5.4750459493849855,
    8.385762759790753,
];
const MIN_FILLS: [f64; 5] = [0.20, 0.26, 0.29, 0.28, 0.29];

pub(super) fn place(side: usize, terrain: &[u8], protected: &[bool], seed: u32) -> Vec<u8> {
    let mut rng = SeedStream::from_seed(seed ^ 0x43555354);
    let support: Vec<_> = terrain
        .iter()
        .zip(protected)
        .map(|(&id, &reserved)| matches!(id, 32..=35 | 128 | 129) && !reserved)
        .collect();
    let support_count = support.iter().filter(|&&b| b).count();
    let total = (support_count as f64 * 53.0 / 100.0).round_ties_even() as usize;
    let targets = targets(total);
    let mut resources = vec![0; terrain.len()];
    let mut counts = [0; 5];

    if total != 0 {
        let mut survival: f64 = 1.0;
        let mut goals = [0; 5];
        for i in (0..5).rev() {
            let probability =
                (targets[i] as f64 / support_count as f64 / survival.max(1e-9)).min(0.98);
            goals[i] = (probability * support_count as f64).round_ties_even() as usize;
            survival *= 1.0 - probability;
        }

        for family in 0..5 {
            let mut written = 0;
            let mut touched = vec![false; resources.len()];
            let min_progress = (37.0 * MIN_FILLS[family]).round_ties_even() as usize;
            let max_attempts = 256.max(goals[family].max(1).div_ceil(min_progress) * 8);
            for _ in 0..max_attempts {
                if written >= goals[family] {
                    break;
                }
                let radius = radius(&mut rng);
                let fill = rng.uniform(MIN_FILLS[family], 1.0);
                let Some(centre) = random_point(side, &mut rng, |i| support[i] && !touched[i])
                else {
                    break;
                };
                let zone = zone(
                    side,
                    centre,
                    radius,
                    fill,
                    goals[family] - written,
                    &mut rng,
                    |i| support[i],
                );
                for (&i, quantity) in zone.iter().zip(rng.resource_quantities(zone.len())) {
                    write(&mut resources, &mut counts, family, i, quantity);
                    if !touched[i] {
                        touched[i] = true;
                        written += 1;
                    }
                }
            }
        }

        let mut occupied = counts.iter().sum::<usize>();
        while occupied < total {
            let family = (0..5)
                .filter(|&i| targets[i] != 0)
                .max_by_key(|&i| (targets[i].saturating_sub(counts[i]), 5 - i))
                .unwrap();
            let radius = radius(&mut rng);
            let available = |i| support[i] && resources[i] == 0;
            let centre =
                random_point(side, &mut rng, available).expect("minimum mineral occupancy");
            let zone = zone(
                side,
                centre,
                radius,
                1.0,
                total - occupied,
                &mut rng,
                available,
            );
            occupied += zone.len();
            for (&i, quantity) in zone.iter().zip(rng.resource_quantities(zone.len())) {
                write(&mut resources, &mut counts, family, i, quantity);
            }
        }

        if occupied > total {
            let included: Vec<_> = resources
                .iter()
                .enumerate()
                .filter_map(|(i, &id)| {
                    let family = usize::from(id >> 4);
                    (family != 0 && counts[family - 1] > targets[family - 1]).then_some(i)
                })
                .collect();
            let candidates = if included.is_empty() {
                resources
                    .iter()
                    .enumerate()
                    .filter_map(|(i, &id)| (id != 0).then_some(i))
                    .collect()
            } else {
                included
            };
            for i in rng
                .permutation(candidates.len())
                .into_iter()
                .take(occupied - total)
            {
                resources[candidates[i]] = 0;
            }
        }
    }

    let fish: Vec<_> = (1..side - 1)
        .flat_map(|y| (1..side - 1).map(move |x| y * side + x))
        .filter(|&i| terrain[i] <= 7 && !protected[i])
        .collect();
    let target = (fish.len() as f64 * 36.5 / 100.0).round_ties_even() as usize;
    if target != 0 {
        let chosen = rng.choice(fish.len(), target);
        for (i, quantity) in chosen.into_iter().zip(rng.resource_quantities(target)) {
            resources[fish[i]] = quantity;
        }
    }
    resources
}

fn targets(total: usize) -> [usize; 5] {
    let sum = SHARES.iter().sum::<f64>();
    let exact = SHARES.map(|share| total as f64 * (share / sum));
    let mut targets = exact.map(|value| value.floor() as usize);
    let mut ranking = [0, 1, 2, 3, 4];
    ranking.sort_by(|&a, &b| exact[b].fract().total_cmp(&exact[a].fract()));
    let left = total - targets.iter().sum::<usize>();
    for &i in &ranking[..left] {
        targets[i] += 1;
    }
    targets
}

fn radius(rng: &mut SeedStream) -> i32 {
    let draw = rng.uniform(0.0, 1.0);
    if draw < 0.30 {
        3
    } else if draw < 0.80 {
        4
    } else {
        5
    }
}

pub(super) fn random_point(
    side: usize,
    rng: &mut SeedStream,
    legal: impl Fn(usize) -> bool,
) -> Option<Point> {
    for _ in 0..256 {
        let y = rng.below(side);
        let x = rng.below(side);
        if legal(y * side + x) {
            return Some((x as i32, y as i32));
        }
    }
    let legal: Vec<_> = (0..side * side).filter(|&i| legal(i)).collect();
    if legal.is_empty() {
        return None;
    }
    let i = legal[rng.below(legal.len())];
    Some(((i % side) as i32, (i / side) as i32))
}

pub(super) fn zone(
    side: usize,
    centre: Point,
    radius: i32,
    fill: f64,
    remaining: usize,
    rng: &mut SeedStream,
    legal: impl Fn(usize) -> bool,
) -> Vec<usize> {
    let (cx, cy) = centre;
    let limit = side as i32 - 1;
    let mut cells = Vec::new();
    for y in (cy - radius).max(0)..=(cy + radius).min(limit) {
        for x in (cx - radius).max(0)..=(cx + radius).min(limit) {
            let i = y as usize * side + x as usize;
            if hex_distance((x, y), centre) <= radius && legal(i) {
                cells.push(i);
            }
        }
    }
    let count = ((cells.len() as f64 * fill).round_ties_even() as usize)
        .max(1)
        .min(remaining);
    if cells.len() <= count {
        return cells;
    }
    let centre_index = cy as usize * side + cx as usize;
    let centre_pos = cells
        .iter()
        .position(|&i| i == centre_index)
        .expect("centre of mineral zone");
    cells.remove(centre_pos);
    let mut selected = vec![centre_index];
    selected.extend(
        rng.choice(cells.len(), count - 1)
            .into_iter()
            .map(|j| cells[j]),
    );
    rng.permutation(selected.len())
        .into_iter()
        .map(|j| selected[j])
        .collect()
}

pub(super) fn write(
    resources: &mut [u8],
    counts: &mut [usize; 5],
    family: usize,
    i: usize,
    quantity: u8,
) {
    let old = resources[i] >> 4;
    if old != 0 {
        counts[usize::from(old - 1)] -= 1;
    }
    resources[i] = FAMILIES[family] | quantity;
    counts[family] += 1;
}
