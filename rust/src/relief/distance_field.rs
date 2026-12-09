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

pub(super) fn squared_grid_distances(
    width: usize,
    height: usize,
    feature: impl Fn(usize) -> bool,
) -> Vec<i32> {
    let mut output = vec![0; width * height];
    let limit = width.max(height);
    let mut line = vec![0; limit];
    let mut buffer = vec![0; limit];
    let mut sites = vec![0; limit];
    let mut ends = vec![0.0; limit + 1];
    for y in 0..height {
        for (x, cell) in line[..width].iter_mut().enumerate() {
            *cell = if feature(y * width + x) { 0 } else { FAR };
        }
        transform_line(
            &line[..width],
            &mut output[y * width..(y + 1) * width],
            &mut sites,
            &mut ends,
        );
    }
    for x in 0..width {
        for y in 0..height {
            line[y] = output[y * width + x];
        }
        transform_line(
            &line[..height],
            &mut buffer[..height],
            &mut sites,
            &mut ends,
        );
        for y in 0..height {
            output[y * width + x] = buffer[y];
        }
    }
    output
}
