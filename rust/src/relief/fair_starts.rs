//! R4 Équilibré: resource access over the terrain before objects.

use super::{
    player_starts::{
        candidates, components, distance_squared, farthest, hex_distance, mountain, validate_input,
        PlayerStarts, Point, HEX, MIN_SPACING,
    },
    seed_stream::SeedStream,
    StartArea, StartError,
};

const RADIUS: i32 = 75;
type Minerals = [f64; 5];

struct ResourceAccess<'a> {
    side: usize,
    land: Vec<bool>,
    mountains: Vec<usize>,
    deposits: &'a [u8],
    mountain_count: usize,
}

impl<'a> ResourceAccess<'a> {
    fn new(area: &'a StartArea) -> Self {
        let side = area.side;
        let land = area
            .terrain
            .iter()
            .zip(&area.access)
            .map(|(&id, &access)| id >= 8 && access == 0)
            .collect();
        let (mountains, mountain_count) = components(side, |i| mountain(area.terrain[i]));
        Self {
            side,
            land,
            mountains,
            deposits: &area.resources,
            mountain_count,
        }
    }

    fn metrics(&self, (x, y): Point) -> Minerals {
        let x0 = (x - RADIUS).max(0);
        let y0 = (y - RADIUS).max(0);
        let x1 = (x + RADIUS + 1).min(self.side as i32);
        let y1 = (y + RADIUS + 1).min(self.side as i32);
        let width = (x1 - x0) as usize;
        let local = |(px, py): Point| (py - y0) as usize * width + (px - x0) as usize;
        let absolute = |(px, py): Point| py as usize * self.side + px as usize;
        let in_disk = |p| hex_distance((x, y), p) <= RADIUS;
        let mut reached = vec![false; width * (y1 - y0) as usize];
        let mut visible = vec![false; self.mountain_count + 1];
        let mut pending = vec![(x, y)];
        reached[local((x, y))] = true;
        while let Some((px, py)) = pending.pop() {
            visible[self.mountains[absolute((px, py))]] = true;
            for (dx, dy) in HEX {
                let point = (px + dx, py + dy);
                if point.0 < x0 || point.0 >= x1 || point.1 < y0 || point.1 >= y1 || !in_disk(point)
                {
                    continue;
                }
                let i = absolute(point);
                visible[self.mountains[i]] = true;
                let location = local(point);
                if self.land[i] && !reached[location] {
                    reached[location] = true;
                    pending.push(point);
                }
            }
        }
        visible[0] = false;
        let mut totals = [0.0; 5];
        for py in y0..y1 {
            for px in x0..x1 {
                let i = absolute((px, py));
                let family = self.deposits[i] >> 4;
                if visible[self.mountains[i]] && (1..=5).contains(&family) && in_disk((px, py)) {
                    totals[usize::from(family - 1)] += f64::from(self.deposits[i] & 15);
                }
            }
        }
        totals
    }
}

fn percentile_scale(metrics: &[Minerals]) -> Minerals {
    let q = (metrics.len() - 1) as f64 * 0.75;
    let (a, b) = (q.floor() as usize, q.ceil() as usize);
    std::array::from_fn(|family| {
        let mut values: Vec<_> = metrics.iter().map(|m| m[family]).collect();
        values.sort_unstable_by(f64::total_cmp);
        let t = q.fract();
        let delta = values[b] - values[a];
        (if t < 0.5 {
            values[a] + delta * t
        } else {
            values[b] - delta * (1.0 - t)
        })
        .max(1.0)
    })
}

fn arrangement(
    measures: impl Iterator<Item = Minerals> + Clone,
    count: usize,
    scale: Minerals,
) -> f64 {
    let quality = measures
        .map(|metrics| std::array::from_fn::<_, 5, _>(|i| (metrics[i] / scale[i]).min(2.0)));
    let mut scores = [0.0; 5];
    let mut weakest = f64::INFINITY;
    let mut strength = 0.0;
    for row in quality.clone() {
        let player_mean = row.iter().sum::<f64>() / 5.0;
        weakest = weakest.min(player_mean);
        strength += player_mean;
        for i in 0..5 {
            scores[i] += row[i];
        }
    }
    let n = count as f64;
    let means = scores.map(|value| value / n);
    let mut disparity = 0.0;
    let mut active = 0;
    for i in 0..5 {
        if means[i] > 0.0 {
            let variance = quality
                .clone()
                .map(|row| (row[i] - means[i]).powi(2))
                .sum::<f64>()
                / n;
            disparity += variance.sqrt() / means[i];
            active += 1;
        }
    }
    if active != 0 {
        disparity /= f64::from(active);
    }
    weakest + 0.25 * (strength / n) - 0.5 * disparity
}

fn spacing(count: usize, preferred: f64, mut squared: impl FnMut(usize, usize) -> i32) -> f64 {
    if count < 2 {
        return 0.0;
    }
    let mut total = 0.0;
    let mut worst: f64 = 0.0;
    for i in 0..count {
        let nearest = (0..count)
            .filter(|&j| j != i)
            .map(|j| squared(i, j))
            .min()
            .unwrap();
        let deficit = (1.0 - f64::from(nearest).sqrt() / preferred).max(0.0);
        worst = worst.max(deficit);
        total += deficit;
    }
    0.75 * (0.65 * worst + 0.35 * (total / count as f64))
}

struct ScoredPool {
    points: Vec<Point>,
    metrics: Vec<Minerals>,
    distances: Vec<Vec<i32>>,
    scale: Minerals,
    preferred: f64,
}

impl ScoredPool {
    fn score(&self, group: &[usize]) -> f64 {
        arrangement(
            group.iter().map(|&i| self.metrics[i]),
            group.len(),
            self.scale,
        ) - spacing(group.len(), self.preferred, |i, j| {
            self.distances[group[i]][group[j]]
        })
    }

    fn search(&self, players: usize, first_choices: &[usize], minimum: f64) -> Option<Vec<Point>> {
        let threshold = minimum * minimum;
        let mut winner = None;
        let mut high = f64::NEG_INFINITY;
        for &first in first_choices {
            let mut picked = vec![first];
            while picked.len() < players {
                let mut best = None;
                let mut best_value = f64::NEG_INFINITY;
                for i in 0..self.points.len() {
                    let nearest = picked.iter().map(|&j| self.distances[i][j]).min().unwrap();
                    if f64::from(nearest) < threshold {
                        continue;
                    }
                    picked.push(i);
                    let value =
                        self.score(&picked) + 0.025 * (f64::from(nearest).sqrt() / 100.0).min(2.0);
                    picked.pop();
                    if value > best_value {
                        best_value = value;
                        best = Some(i);
                    }
                }
                let Some(i) = best else {
                    break;
                };
                picked.push(i);
            }
            if picked.len() == players {
                let score = self.score(&picked);
                if score > high {
                    high = score;
                    winner = Some(picked.iter().map(|&i| self.points[i]).collect());
                }
            }
        }
        winner
    }

    fn refine(&self, positions: &mut [Point], resources: &ResourceAccess, minimum: f64) {
        let mut values: Vec<_> = positions.iter().map(|&p| resources.metrics(p)).collect();
        let threshold = minimum * minimum;
        let score = |pts: &[Point], vals: &[Minerals]| {
            arrangement(vals.iter().copied(), pts.len(), self.scale)
                - spacing(pts.len(), self.preferred, |i, j| {
                    distance_squared(pts[i], pts[j])
                })
        };
        for _ in 0..2 {
            let mut changed = false;
            for slot in 0..positions.len() {
                let mut current = score(positions, &values);
                let mut winner = (positions[slot], values[slot]);
                for (&point, &metrics) in self.points.iter().zip(&self.metrics) {
                    if positions.iter().enumerate().any(|(i, &p)| {
                        i != slot && f64::from(distance_squared(p, point)) < threshold
                    }) {
                        continue;
                    }
                    positions[slot] = point;
                    values[slot] = metrics;
                    let quality = score(positions, &values);
                    if quality > current + 1e-12 {
                        current = quality;
                        winner = (point, metrics);
                        changed = true;
                    }
                }
                (positions[slot], values[slot]) = winner;
            }
            if !changed {
                break;
            }
        }
    }
}

pub(super) fn select(
    area: &StartArea,
    seed: u32,
    players: usize,
) -> Result<PlayerStarts, StartError> {
    validate_input(area, players)?;
    let points = candidates(area);
    if points.is_empty() {
        return Ok(PlayerStarts::new(&[], players, 0, 0));
    }
    let mut rng = SeedStream::new(seed, "fair_starts");
    let shuffled = rng.permutation(points.len());
    let tiles = area.side.div_ceil(12);
    let mut visited = vec![false; tiles * tiles];
    let mut sample = Vec::new();
    for &i in &shuffled {
        let (x, y) = points[i];
        let tile = y as usize / 12 * tiles + x as usize / 12;
        if !visited[tile] {
            visited[tile] = true;
            sample.push(points[i]);
        }
    }
    if sample.len() > 256 {
        sample = rng
            .choice(sample.len(), 256)
            .into_iter()
            .map(|i| sample[i])
            .collect();
    }
    let resources = ResourceAccess::new(area);
    let preferred = (0.65
        * (resources.land.iter().filter(|&&id| id).count() as f64 / players as f64).sqrt())
    .clamp(f64::from(MIN_SPACING), f64::from(2 * RADIUS));
    let metrics: Vec<_> = sample
        .iter()
        .map(|&point| resources.metrics(point))
        .collect();
    let distances = sample
        .iter()
        .map(|&p| sample.iter().map(|&q| distance_squared(p, q)).collect())
        .collect();
    let pool = ScoredPool {
        points: sample,
        scale: percentile_scale(&metrics),
        metrics,
        distances,
        preferred,
    };
    let first_choices = rng.permutation(pool.points.len());
    let first_choices = &first_choices[..first_choices.len().min(64)];

    let mut selected = Vec::new();
    let mut previous = f64::INFINITY;
    for factor in [1.0, 0.85, 0.70, 0.0] {
        let minimum = (preferred * factor).max(f64::from(MIN_SPACING));
        if minimum == previous {
            continue;
        }
        previous = minimum;
        if let Some(scored) = pool.search(players, first_choices, minimum) {
            selected = scored;
            break;
        }
        selected = farthest(
            &points,
            players,
            &shuffled[..shuffled.len().min(64)],
            minimum,
        );
        if selected.len() == players {
            pool.refine(&mut selected, &resources, minimum);
            break;
        }
    }
    let selected: Vec<_> = rng
        .permutation(selected.len())
        .into_iter()
        .map(|i| selected[i])
        .collect();
    Ok(PlayerStarts::new(
        &selected,
        players,
        points.len(),
        pool.points.len(),
    ))
}
