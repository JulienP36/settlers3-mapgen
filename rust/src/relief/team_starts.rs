//! Continental Par équipes: spread starts, then assign geographical groups.

use super::{
    player_starts::{
        candidates, components, distance_squared, farthest, hex_distance, mountain, validate_input,
        PlayerStarts, Point, MIN_SPACING,
    },
    seed_stream::SeedStream,
    StartArea, StartError,
};

const FAR: i32 = 1 << 28;

/// Lower envelope of the one-dimensional squared-distance parabolas.
fn transform_line(line: &[i32], out: &mut [i32], sites: &mut [usize], ends: &mut [f64]) {
    let mut top = 0;
    sites[0] = 0;
    ends[0] = f64::NEG_INFINITY;
    ends[1] = f64::INFINITY;
    for q in 1..line.len() {
        let q2 = (q * q) as i32;
        let mut cross;
        loop {
            let previous = sites[top];
            cross = f64::from(line[q] + q2 - line[previous] - (previous * previous) as i32)
                / (2 * (q - previous)) as f64;
            if cross > ends[top] {
                break;
            }
            top -= 1;
        }
        top += 1;
        sites[top] = q;
        ends[top] = cross;
        ends[top + 1] = f64::INFINITY;
    }
    top = 0;
    for (q, target) in out.iter_mut().enumerate() {
        while ends[top + 1] < q as f64 {
            top += 1;
        }
        *target = (q as i32 - sites[top] as i32).pow(2) + line[sites[top]];
    }
}

fn squared_distances(side: usize, feature: impl Fn(usize) -> bool) -> Vec<i32> {
    let mut output = vec![0; side * side];
    let mut line = vec![0; side];
    let mut buffer = vec![0; side];
    let mut sites = vec![0; side];
    let mut ends = vec![0.0; side + 1];
    for y in 0..side {
        for (x, cell) in line.iter_mut().enumerate() {
            *cell = if feature(y * side + x) { 0 } else { FAR };
        }
        transform_line(
            &line,
            &mut output[y * side..(y + 1) * side],
            &mut sites,
            &mut ends,
        );
    }
    for x in 0..side {
        for y in 0..side {
            line[y] = output[y * side + x];
        }
        transform_line(&line, &mut buffer, &mut sites, &mut ends);
        for y in 0..side {
            output[y * side + x] = buffer[y];
        }
    }
    output
}

fn terrain_quality(area: &StartArea, points: &[Point]) -> Vec<f64> {
    let side = area.side;
    let (masses, count) = components(side, |i| area.terrain[i] >= 8);
    let absolute = |(x, y): Point| y as usize * side + x as usize;
    let mut candidates_by_mass = vec![Vec::new(); count + 1];
    for (i, &point) in points.iter().enumerate() {
        candidates_by_mass[masses[absolute(point)]].push((i, absolute(point)));
    }
    let mut quality = vec![0.0; points.len()];
    let clearance = squared_distances(side, |i| area.terrain[i] != 16);
    for (mass, points) in candidates_by_mass.iter().enumerate() {
        if points.is_empty() {
            continue;
        }
        let features: [fn(u8) -> bool; 2] = [mountain, |id| matches!(id, 0x60..=0x63)];
        let scores: Vec<_> = features
            .into_iter()
            .filter_map(|feature| {
                let on_mass = |i: usize| masses[i] == mass && feature(area.terrain[i]);
                (0..side * side)
                    .any(on_mass)
                    .then(|| squared_distances(side, on_mass))
            })
            .collect();
        for &(slot, cell) in points {
            if !scores.is_empty() {
                let score = |field: &Vec<i32>| 1.0 / (1.0 + f64::from(field[cell]).sqrt() / 60.0);
                let min = scores.iter().map(score).fold(f64::INFINITY, f64::min);
                let mean = scores.iter().map(score).sum::<f64>() / scores.len() as f64;
                quality[slot] = 0.65 * min + 0.35 * mean;
            }
            quality[slot] += 0.1 * (f64::from(clearance[cell]).sqrt() / 12.0).min(1.0);
        }
    }
    quality
}

fn geographical_assignment(points: &[Point], teams: &[u8], rng: &mut SeedStream) -> Vec<usize> {
    let mut groups: Vec<Vec<usize>> = Vec::new();
    let mut group_by_team = [None; 21];
    for (i, &team) in teams.iter().take(points.len()).enumerate() {
        let mut add_group = || {
            groups.push(Vec::new());
            groups.len() - 1
        };
        let group = if team == 0 {
            add_group()
        } else {
            *group_by_team[usize::from(team)].get_or_insert_with(add_group)
        };
        groups[group].push(i);
    }
    if groups.len() <= 1 || groups.len() == points.len() {
        return rng.permutation(points.len());
    }

    let xy: Vec<_> = points
        .iter()
        .map(|&(x, y)| {
            (
                f64::from(x) - 0.5 * f64::from(y),
                0.75_f64.sqrt() * f64::from(y),
            )
        })
        .collect();
    let n = points.len();
    let (orders, group_orders): (Vec<Vec<usize>>, Vec<_>) = if groups.len() == 2 {
        let orders = (0..96)
            .map(|i| {
                let angle = f64::from(i) * (std::f64::consts::TAU / 96.0);
                let projected: Vec<_> = xy
                    .iter()
                    .map(|&(x, y)| x * angle.cos() + y * angle.sin())
                    .collect();
                let mut order: Vec<_> = (0..n).collect();
                order.sort_by(|&a, &b| projected[a].partial_cmp(&projected[b]).unwrap());
                order
            })
            .collect();
        (orders, vec![rng.permutation(2)])
    } else {
        let (cx, cy) = xy
            .iter()
            .fold((0.0, 0.0), |(sx, sy), &(x, y)| (sx + x, sy + y));
        let angles: Vec<_> = xy
            .iter()
            .map(|&(x, y)| (y - cy / n as f64).atan2(x - cx / n as f64))
            .collect();
        let mut angular: Vec<_> = (0..n).collect();
        angular.sort_by(|&a, &b| angles[a].partial_cmp(&angles[b]).unwrap());
        let orders = rng
            .permutation(n)
            .into_iter()
            .map(|cut| {
                let mut order = angular.clone();
                order.rotate_left(cut);
                order
            })
            .collect();
        let group_orders = (0..32).map(|_| rng.permutation(groups.len())).collect();
        (orders, group_orders)
    };
    let mut winner = vec![0; n];
    let mut best = f64::INFINITY;
    let mut assignment = vec![0; n];
    for group_order in group_orders {
        for order in &orders {
            let mut offset = 0;
            let mut cost = 0.0;
            for &group in &group_order {
                let members = &groups[group];
                let indices = &order[offset..offset + members.len()];
                offset += members.len();
                let (sx, sy) = indices
                    .iter()
                    .fold((0.0, 0.0), |(sx, sy), &i| (sx + xy[i].0, sy + xy[i].1));
                let (cx, cy) = (sx / members.len() as f64, sy / members.len() as f64);
                for (&slot, &i) in members.iter().zip(indices) {
                    assignment[slot] = i;
                    cost += (xy[i].0 - cx).powi(2) + (xy[i].1 - cy).powi(2);
                }
            }
            if cost < best - 1e-9 {
                best = cost;
                winner.copy_from_slice(&assignment);
            }
        }
    }
    winner
}

pub(super) fn select(
    area: &StartArea,
    seed: u32,
    teams: &[u8],
) -> Result<PlayerStarts, StartError> {
    let players = teams.len();
    validate_input(area, players)?;
    if teams.iter().any(|&team| team > 20) {
        return Err(StartError::Slots);
    }
    let all = candidates(area);
    if all.is_empty() {
        return Ok(PlayerStarts::new(&[], players, 0, 0));
    }
    let mut rng = SeedStream::new(seed, "starts_bridge");
    let points: Vec<_> = if all.len() > 16_000 {
        rng.choice(all.len(), 16_000)
            .into_iter()
            .map(|i| all[i])
            .collect()
    } else {
        all.clone()
    };
    let land = area.terrain.iter().filter(|&&id| id >= 8).count();
    let preferred = (0.65 * (land as f64 / players as f64).sqrt()).clamp(65.0, 150.0);
    let quality = terrain_quality(area, &points);
    let mut best_score = f64::NEG_INFINITY;
    let mut best = Vec::new();
    for _ in 0..24.min(points.len()) {
        let mut chosen = vec![rng.below(points.len())];
        let mut nearest = vec![i32::MAX; points.len()];
        let mut hex = vec![i32::MAX; points.len()];
        while chosen.len() < players {
            let pivot = points[*chosen.last().unwrap()];
            let mut best = None;
            let mut best_score = f64::NEG_INFINITY;
            for (i, &point) in points.iter().enumerate() {
                nearest[i] = nearest[i].min(distance_squared(point, pivot));
                if nearest[i] < MIN_SPACING.pow(2) {
                    continue;
                }
                hex[i] = hex[i].min(hex_distance(point, pivot));
                let score = (f64::from(hex[i]) / preferred).min(1.8) + 0.8 * quality[i];
                if score > best_score {
                    best_score = score;
                    best = Some(i);
                }
            }
            let Some(i) = best else {
                break;
            };
            chosen.push(i);
        }
        let mut spread = 0.0;
        if chosen.len() > 1 {
            for &i in &chosen {
                let nearest = chosen
                    .iter()
                    .filter(|&&j| j != i)
                    .map(|&j| distance_squared(points[i], points[j]))
                    .min()
                    .unwrap();
                spread += (f64::from(nearest).sqrt() / preferred).min(1.0);
            }
        }
        let n = chosen.len() as f64;
        let mean = chosen.iter().map(|&i| quality[i]).sum::<f64>() / n;
        let score = spread / n + 0.8 * mean;
        if chosen.len() > best.len() || (chosen.len() == best.len() && score > best_score) {
            best_score = score;
            best = chosen;
        }
    }
    let mut selected: Vec<_> = best.into_iter().map(|i| points[i]).collect();
    if selected.len() < players && all.len() > points.len() {
        let order = rng.permutation(all.len());
        let complete = farthest(&all, players, &order[..32], f64::from(MIN_SPACING));
        if complete.len() > selected.len() {
            selected = complete;
        }
    }
    let assigned: Vec<_> = geographical_assignment(&selected, teams, &mut rng)
        .into_iter()
        .map(|i| selected[i])
        .collect();
    Ok(PlayerStarts::new(
        &assigned,
        players,
        all.len(),
        points.len(),
    ))
}
