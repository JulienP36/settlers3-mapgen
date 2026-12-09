//! Local island contour noise in the R4 coordinate and random streams.

use super::seed_stream::SeedStream;
use std::sync::OnceLock;

const NORMAL_EDGE: f64 = 3.654_152_885_361_009;

struct NormalTable {
    width: [f64; 256],
    density: [f64; 256],
    limit: [u64; 256],
}

fn normal_table() -> &'static NormalTable {
    static TABLE: OnceLock<NormalTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        let unit = (1_u64 << 52) as f64;
        let mut table = NormalTable {
            width: [0.0; 256],
            density: [0.0; 256],
            limit: [0; 256],
        };
        let mut edge = NORMAL_EDGE;
        let f = |x: f64| (-0.5 * x * x).exp();
        // Equal-area ziggurat strips for the 256-layer standard normal.
        let tail_width = 8.683_627_060_801_306e-16 * unit;
        let area = tail_width * f(edge);
        table.width[0] = tail_width / unit;
        table.width[255] = edge / unit;
        table.density[0] = 1.0;
        table.density[255] = f(edge);
        table.limit[0] = (edge / tail_width * unit) as u64;
        for i in (1..255).rev() {
            let next = (-2.0 * (area / edge + f(edge)).ln()).sqrt();
            table.limit[i + 1] = (next / edge * unit) as u64;
            table.width[i] = next / unit;
            table.density[i] = f(next);
            edge = next;
        }
        table
    })
}

pub(super) fn normal(rng: &mut SeedStream) -> f64 {
    let table = normal_table();
    loop {
        let bits = rng.next_u64();
        let strip = (bits & 255) as usize;
        let magnitude = (bits >> 9) & ((1_u64 << 52) - 1);
        let sign = if bits & 256 == 0 { 1.0 } else { -1.0 };
        let x = sign * magnitude as f64 * table.width[strip];
        if magnitude < table.limit[strip] {
            return x;
        }
        if strip == 0 {
            loop {
                let xx = -(-rng.uniform(0.0, 1.0)).ln_1p() / NORMAL_EDGE;
                let yy = -(-rng.uniform(0.0, 1.0)).ln_1p();
                if yy + yy > xx * xx {
                    return if (magnitude >> 8) & 1 == 0 {
                        NORMAL_EDGE + xx
                    } else {
                        -(NORMAL_EDGE + xx)
                    };
                }
            }
        }
        let line = table.density[strip]
            + (table.density[strip - 1] - table.density[strip]) * rng.uniform(0.0, 1.0);
        if line < (-0.5 * x * x).exp() {
            return x;
        }
    }
}

fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut v = (x as u32)
        .wrapping_mul(0x1f123bb5)
        .wrapping_add((y as u32).wrapping_mul(0x5f356495))
        .wrapping_add(seed.wrapping_mul(0x6c8e9cf5));
    v ^= v >> 16;
    v = v.wrapping_mul(0x7feb352d);
    v ^= v >> 15;
    v = v.wrapping_mul(0x846ca68b);
    v ^ (v >> 16)
}

pub(super) fn simplex(x: f32, y: f32, seed: u32) -> f32 {
    const F: f32 = 0.366_025_4;
    const G: f32 = 0.211_324_87;
    const GRAD: [(f32, f32); 8] = [
        (1., 1.),
        (-1., 1.),
        (1., -1.),
        (-1., -1.),
        (1., 0.),
        (-1., 0.),
        (0., 1.),
        (0., -1.),
    ];
    let skew = (x + y) * F;
    let i = (x + skew).floor() as i32;
    let j = (y + skew).floor() as i32;
    let unskew = (i + j) as f32 * G;
    let dx = x - (i as f32 - unskew);
    let dy = y - (j as f32 - unskew);
    let di = i32::from(dx > dy);
    let dj = 1 - di;
    let corner = |ix, iy, x: f32, y: f32| {
        let scale = 0.5 - x * x - y * y;
        if scale <= 0.0 {
            return 0.0;
        }
        let (gx, gy) = GRAD[(hash(ix, iy, seed) & 7) as usize];
        libm::powf(scale, 4.0) * (gx * x + gy * y)
    };
    (70.0
        * (corner(i, j, dx, dy)
            + corner(i + di, j + dj, dx - di as f32 + G, dy - dj as f32 + G)
            + corner(i + 1, j + 1, dx - 1.0 + 2.0 * G, dy - 1.0 + 2.0 * G)))
    .clamp(-1.0, 1.0)
}

pub(super) fn simplex_wide(x: f64, y: f64, seed: u32) -> f32 {
    simplex_sample(x, y, seed, None)
}

fn simplex_sample(x: f64, y: f64, seed: u32, gradients: Option<&[(f64, f64); 32]>) -> f32 {
    const F: f32 = 0.366_025_4;
    const G: f32 = 0.211_324_87;
    const GRAD: [(f64, f64); 8] = [
        (1., 1.),
        (-1., 1.),
        (1., -1.),
        (-1., -1.),
        (1., 0.),
        (-1., 0.),
        (0., 1.),
        (0., -1.),
    ];
    let skew = (x + y) * f64::from(F);
    let i = (x + skew).floor() as i32;
    let j = (y + skew).floor() as i32;
    let unskew = (i + j) as f32 * G;
    let dx = x - f64::from(i as f32 - unskew);
    let dy = y - f64::from(j as f32 - unskew);
    let di = i32::from(dx > dy);
    let dj = 1 - di;
    let corner = |ix, iy, x: f64, y: f64| {
        let scale = 0.5 - x * x - y * y;
        let index = hash(ix, iy, seed) as usize;
        let (gx, gy) = gradients.map_or(GRAD[index & 7], |table| table[index & 31]);
        let scale = scale.max(0.0);
        let square = scale * scale;
        square * square * (gx * x + gy * y)
    };
    (70.0
        * (corner(i, j, dx, dy)
            + corner(
                i + di,
                j + dj,
                dx - f64::from(di) + f64::from(G),
                dy - f64::from(dj) + f64::from(G),
            )
            + corner(
                i + 1,
                j + 1,
                dx - 1.0 + f64::from(2.0 * G),
                dy - 1.0 + f64::from(2.0 * G),
            )))
    .clamp(-1.0, 1.0) as f32
}

pub(super) fn gaussian(
    field: &[f64],
    width: usize,
    height: usize,
    sigma: f64,
    single: bool,
) -> Vec<f64> {
    let radius = (4.0 * sigma + 0.5) as i32;
    let mut weights: Vec<f64> = (-radius..=radius)
        .map(|d| (-0.5 / (sigma * sigma) * f64::from(d * d)).exp())
        .collect();
    let sum = weights.iter().sum::<f64>();
    for w in &mut weights {
        *w /= sum;
    }
    let store = |value: f64| {
        if single {
            f64::from(value as f32)
        } else {
            value
        }
    };
    let mut intermediate = vec![0.0; field.len()];
    let mut output = intermediate.clone();
    for y in 0..height {
        for x in 0..width {
            intermediate[y * width + x] = store(
                weights
                    .iter()
                    .zip(-radius..=radius)
                    .map(|(&w, dy)| {
                        let py = (y as i32 + dy).clamp(0, height as i32 - 1) as usize;
                        field[py * width + x] * w
                    })
                    .sum(),
            );
        }
    }
    for y in 0..height {
        for x in 0..width {
            output[y * width + x] = store(
                weights
                    .iter()
                    .zip(-radius..=radius)
                    .map(|(&w, dx)| {
                        let px = (x as i32 + dx).clamp(0, width as i32 - 1) as usize;
                        intermediate[y * width + px] * w
                    })
                    .sum(),
            );
        }
    }
    output
}

pub(super) fn octave_signal(width: usize, height: usize, wavelength: f64, seed: u32) -> Vec<f32> {
    octave_points(&rectangle(width, height), wavelength, seed, false)
}

fn rectangle(width: usize, height: usize) -> Vec<(usize, usize)> {
    (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .collect()
}

fn rounded_gradients() -> &'static [(f64, f64); 32] {
    static TABLE: OnceLock<[(f64, f64); 32]> = OnceLock::new();
    TABLE.get_or_init(|| {
        let angles = [0.25, 0.75, -0.25, -0.75, 0.0, 1.0, 0.5, -0.5];
        std::array::from_fn(|i| {
            let base = (angles[i & 7] * std::f64::consts::PI) as f32;
            let angle =
                f64::from(base) + (i.div_euclid(8) as f64 - 1.5) * (std::f64::consts::PI / 16.0);
            let scale = 1.5_f64.sqrt();
            (
                (libm::cos(angle) * scale) as f32 as f64,
                (libm::sin(angle) * scale) as f32 as f64,
            )
        })
    })
}

pub(super) fn octave_points(
    points: &[(usize, usize)],
    wavelength: f64,
    seed: u32,
    rounded: bool,
) -> Vec<f32> {
    let gradients = rounded.then(rounded_gradients);
    let mut rng = SeedStream::from_seed(seed);
    let mut output = vec![0.0; points.len()];
    let mut period = (wavelength * 1.6).max(8.0);
    let mut amplitude = 1.0_f64;
    let mut total = 0.0;
    for octave in 0..6 {
        if period < 2.0 {
            break;
        }
        let angle = rng.uniform(0.0, std::f64::consts::TAU);
        let sx = rng.uniform(0.0, 256.0);
        let sy = rng.uniform(0.0, 256.0);
        let (cos, sin) = (libm::cos(angle), libm::sin(angle));
        let octave_seed = seed.wrapping_add(octave * 104729);
        for (value, &(x, y)) in output.iter_mut().zip(points) {
            let (x, y) = (x as f64, y as f64);
            let u = (cos * x - sin * y) / period + sx;
            let v = (sin * x + cos * y) / period + sy;
            *value += amplitude as f32 * simplex_sample(u, v, octave_seed, gradients);
        }
        total += amplitude;
        amplitude *= 0.52;
        period *= 0.5;
    }
    for value in &mut output {
        *value /= total as f32;
    }
    output
}

pub(super) fn midpoint_signal(width: usize, height: usize, wavelength: f64, seed: u32) -> Vec<f32> {
    midpoint_points_at_precision(&rectangle(width, height), wavelength, seed, false)
}

pub(super) fn midpoint_points(points: &[(usize, usize)], wavelength: f64, seed: u32) -> Vec<f32> {
    midpoint_points_at_precision(points, wavelength, seed, true)
}

fn midpoint_points_at_precision(
    points: &[(usize, usize)],
    wavelength: f64,
    seed: u32,
    wide: bool,
) -> Vec<f32> {
    let mut rng = SeedStream::from_seed(seed);
    let spacing = 1usize << wavelength.max(8.0).log2().round_ties_even().clamp(3.0, 7.0) as u32;
    let angle = rng.uniform(0.0, std::f64::consts::TAU);
    let (cos, sin) = (libm::cos(angle), libm::sin(angle));
    let mut u = Vec::with_capacity(points.len());
    let mut v = Vec::with_capacity(points.len());
    for &(x, y) in points {
        let (x, y) = (x as f32, y as f32);
        let (nx, ny) = (x / spacing as f32, y / spacing as f32);
        let shift = (spacing as f64 * 0.55) as f32;
        let dx = x + shift * simplex(nx, ny, seed.wrapping_add(811));
        let dy = y + shift * simplex(nx, ny, seed.wrapping_add(977));
        if wide {
            let (dx, dy) = (f64::from(dx), f64::from(dy));
            u.push(cos * dx - sin * dy);
            v.push(sin * dx + cos * dy);
        } else {
            u.push(f64::from(cos as f32 * dx - sin as f32 * dy));
            v.push(f64::from(sin as f32 * dx + cos as f32 * dy));
        }
    }
    let coord_size = |values: &mut [f64], rng: &mut SeedStream| {
        let min = values.iter().copied().fold(f64::INFINITY, f64::min);
        let shift = rng.uniform(0.0, spacing as f64);
        for value in &mut *values {
            *value = if wide {
                *value - min + shift
            } else {
                f64::from((*value - min) as f32 + shift as f32)
            };
        }
        let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        ((max / spacing as f64).ceil() as usize + 1) * spacing + 1
    };
    let grid_w = coord_size(&mut u, &mut rng);
    let grid_h = coord_size(&mut v, &mut rng);
    let mut field = vec![0.0; grid_w * grid_h];
    for y in (0..grid_h).step_by(spacing) {
        for x in (0..grid_w).step_by(spacing) {
            field[y * grid_w + x] = rng.uniform(-1.0, 1.0) as f32;
        }
    }
    let mut scale = spacing / 2;
    while scale > 0 {
        let step = scale * 2;
        let amplitude = 1.1 * scale as f64 / spacing as f64;
        for y in (0..grid_h - 1).step_by(step) {
            for x in (0..grid_w).step_by(step) {
                let i = y * grid_w + x;
                field[i + scale * grid_w] = (f64::from((field[i] + field[i + step * grid_w]) * 0.5)
                    + rng.uniform(-amplitude, amplitude))
                    as f32;
            }
        }
        for y in (0..grid_h).step_by(step) {
            for x in (0..grid_w - 1).step_by(step) {
                let i = y * grid_w + x;
                field[i + scale] = (f64::from((field[i] + field[i + step]) * 0.5)
                    + rng.uniform(-amplitude, amplitude)) as f32;
            }
        }
        for y in (0..grid_h - 1).step_by(step) {
            for x in (0..grid_w - 1).step_by(step) {
                let i = y * grid_w + x;
                let base = (field[i] + field[i + step * grid_w + step]) * 0.375
                    + (field[i + step] + field[i + step * grid_w]) * 0.125;
                field[i + scale * grid_w + scale] =
                    (f64::from(base) + rng.uniform(-amplitude, amplitude)) as f32;
            }
        }
        scale /= 2;
    }
    u.into_iter()
        .zip(v)
        .map(|(x, y)| {
            let (xi, yi) = (x as usize, y as usize);
            let (dx, dy) = (x - xi as f64, y - yi as f64);
            let i = yi * grid_w + xi;
            ((1.0 - dy) * (1.0 - dx) * f64::from(field[i])
                + (1.0 - dy) * dx * f64::from(field[i + 1])
                + dy * (1.0 - dx) * f64::from(field[i + grid_w])
                + dy * dx * f64::from(field[i + grid_w + 1])) as f32
        })
        .collect()
}

/// Match the reduction order of the reference's float32 array sums.
pub(super) fn sum_f32(values: &[f32]) -> f32 {
    match values.len() {
        0..=7 => values.iter().fold(-0.0, |acc, &value| acc + value),
        8..=128 => {
            let mut partial: [f32; 8] = values[..8].try_into().unwrap();
            let chunks = values[8..].chunks_exact(8);
            for chunk in chunks.clone() {
                for (total, &value) in partial.iter_mut().zip(chunk) {
                    *total += value;
                }
            }
            let [a, b, c, d, e, f, g, h] = partial;
            chunks
                .remainder()
                .iter()
                .fold(((a + b) + (c + d)) + ((e + f) + (g + h)), |acc, &value| {
                    acc + value
                })
        }
        length => {
            let split = (length / 2) & !7;
            sum_f32(&values[..split]) + sum_f32(&values[split..])
        }
    }
}
