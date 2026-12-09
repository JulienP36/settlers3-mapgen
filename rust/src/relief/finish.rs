//! Native sculpture and slope relaxation for Continental Classique,.

use super::{FinishedRelief, MirrorMode, NativeRng16, ReliefError};
use std::ops::Range;

const ROCK: u8 = 0x70;
const LOWER_ROCK: u8 = 0xf0;
const HEX_NEIGHBOURS: [(i32, i32); 6] = [(1, 0), (1, 1), (0, 1), (-1, 0), (-1, -1), (0, -1)];
const SCULPTURE_NEIGHBOURS: [(i32, i32); 10] = [
    (0, 0),
    (1, 0),
    (-1, 0),
    (0, 1),
    (0, -1),
    (1, 1),
    (-1, -1),
    (0, 2),
    (-1, 1),
    (1, 2),
];

pub(super) fn finish(
    initial: super::ClassicRelief,
    mut rng: NativeRng16,
    mirror: MirrorMode,
) -> Result<FinishedRelief, ReliefError> {
    let side = initial.side;
    let mut sculpted = initial.normalized.clone();
    let mut terrain = vec![0; side * side];
    if mirror == MirrorMode::None {
        Sculptor {
            side,
            height: &mut sculpted,
            terrain: &mut terrain,
        }
        .run(&mut rng)?;
    }
    let mut relaxed = sculpted.clone();
    let passes = if mirror == MirrorMode::None {
        relax(side, &mut relaxed, &terrain)?
    } else {
        relax_mirrored(side, &mut relaxed)?
    };
    Ok(FinishedRelief {
        initial,
        mirror,
        sculpted,
        relaxed,
        terrain,
        passes,
        rng_state: [rng.a, rng.b, rng.c],
    })
}

struct Sculptor<'a> {
    side: usize,
    height: &'a mut [u8],
    terrain: &'a mut [u8],
}

impl Sculptor<'_> {
    fn run(&mut self, rng: &mut NativeRng16) -> Result<(), ReliefError> {
        let interior: Range<i32> = 1..self.side as i32 - 1;
        for _ in 0..self.side * self.side / 16 {
            // The row draw uses signed division truncating toward zero.
            let row = 1 + (i32::from(rng.next()) * self.side as i32 - 2) / 65536;
            let col = 1 + i32::from(rng.scaled(self.side as u16 - 3));
            if interior.contains(&row) && interior.contains(&col) {
                self.sculpt(row, col)?;
            }
        }
        for row in 1..self.side - 1 {
            for col in 1..self.side - 1 {
                let index = row * self.side + col;
                match self.terrain[index] {
                    ROCK => self.height[index] = self.height[index].wrapping_add(8),
                    LOWER_ROCK => {
                        self.terrain[index] = ROCK;
                        self.height[index] = self.height[index].wrapping_sub(8);
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    fn index(&self, row: i32, col: i32) -> Option<usize> {
        let active = 0..self.side as i32;
        (active.contains(&row) && active.contains(&col))
            .then(|| row as usize * self.side + col as usize)
    }

    fn height(&self, row: i32, col: i32) -> i32 {
        self.index(row, col)
            .map_or(0, |i| i32::from(self.height[i]))
    }

    fn terrain(&self, row: i32, col: i32) -> u8 {
        self.index(row, col).map_or(0, |i| self.terrain[i])
    }

    fn mark(&mut self, row: i32, col: i32, marker: u8) {
        if let Some(i) = self.index(row, col) {
            self.terrain[i] = marker;
        }
    }

    fn sparse(&self, row: i32, col: i32) -> bool {
        HEX_NEIGHBOURS
            .iter()
            .filter(|&&(dr, dc)| matches!(self.terrain(row + dr, col + dc), ROCK | LOWER_ROCK))
            .count()
            <= 2
    }

    fn sculpt(&mut self, row: i32, col: i32) -> Result<(), ReliefError> {
        let height = self.height(row, col);
        if !(31..100).contains(&height)
            || height - self.height(row, col + 1) <= 10
            || SCULPTURE_NEIGHBOURS
                .iter()
                .any(|&(dr, dc)| self.terrain(row + dr, col + dc) == ROCK)
        {
            return Ok(());
        }
        self.mark(row, col, ROCK);
        self.mark(row, col + 1, LOWER_ROCK);
        self.trace_first(row, col)?;
        self.trace_second(row, col)
    }

    // Some state transitions immediately run the next block. Only the
    // transitions falling through the match perform the height check.
    fn trace_first(&mut self, mut row: i32, mut col: i32) -> Result<(), ReliefError> {
        let mut state = 3;
        for _ in 0..(self.side * 8).max(64) {
            match state {
                4 => {
                    if self.height(row - 1, col - 1) - self.height(row - 1, col) <= 5
                        || !self.sparse(row - 1, col - 1)
                    {
                        return Ok(());
                    }
                    self.mark(row - 1, col - 1, ROCK);
                    row -= 1;
                    col -= 1;
                    state = 3;
                    continue;
                }
                3 => {
                    if !self.sparse(row - 1, col) {
                        return Ok(());
                    }
                    let d1 = self.height(row, col) - self.height(row - 1, col);
                    let d2 = self.height(row - 1, col) - self.height(row, col + 1);
                    if d2 <= d1 && d1 > 5 {
                        self.mark(row - 1, col, LOWER_ROCK);
                        state = 4;
                    } else if d2 <= 5 {
                        return Ok(());
                    } else {
                        self.mark(row - 1, col, ROCK);
                        row -= 1;
                        state = 2;
                        continue;
                    }
                }
                2 => {
                    if !self.sparse(row, col + 1) {
                        return Ok(());
                    }
                    let d1 = self.height(row, col) - self.height(row, col + 1);
                    let d2 = self.height(row, col + 1) - self.height(row + 1, col + 1);
                    if d2 <= d1 && d1 > 5 {
                        self.mark(row, col + 1, LOWER_ROCK);
                        state = 3;
                    } else if d2 <= 5 {
                        return Ok(());
                    } else {
                        self.mark(row, col + 1, ROCK);
                        col += 1;
                        state = 1;
                        continue;
                    }
                }
                1 => {
                    if self.height(row, col) - self.height(row + 1, col + 1) <= 5
                        || !self.sparse(row + 1, col + 1)
                    {
                        return Ok(());
                    }
                    self.mark(row + 1, col + 1, LOWER_ROCK);
                    state = 2;
                }
                _ => unreachable!(),
            }
            if !(30..=100).contains(&self.height(row, col)) {
                return Ok(());
            }
        }
        Err(ReliefError::SculptureLimit)
    }

    fn trace_second(&mut self, mut row: i32, mut col: i32) -> Result<(), ReliefError> {
        let mut state = 3;
        for _ in 0..(self.side * 8).max(64) {
            match state {
                4 => {
                    if self.height(row, col) - self.height(row, col + 1) <= 5
                        || !self.sparse(row, col + 1)
                    {
                        return Ok(());
                    }
                    self.mark(row, col + 1, LOWER_ROCK);
                    state = 3;
                    continue;
                }
                3 => {
                    if !self.sparse(row + 1, col + 1) {
                        return Ok(());
                    }
                    let d1 = self.height(row, col) - self.height(row + 1, col + 1);
                    let d2 = self.height(row + 1, col + 1) - self.height(row, col + 1);
                    if d2 <= d1 && d1 > 5 {
                        self.mark(row + 1, col + 1, LOWER_ROCK);
                        state = 2;
                        continue;
                    }
                    if d2 <= 5 {
                        return Ok(());
                    }
                    self.mark(row + 1, col + 1, ROCK);
                    row += 1;
                    col += 1;
                    state = 4;
                }
                2 => {
                    if !self.sparse(row + 1, col) {
                        return Ok(());
                    }
                    let d1 = self.height(row, col) - self.height(row + 1, col);
                    let d2 = self.height(row + 1, col) - self.height(row + 1, col + 1);
                    if d2 <= d1 && d1 > 5 {
                        self.mark(row + 1, col, LOWER_ROCK);
                        state = 1;
                        continue;
                    }
                    if d2 <= 5 {
                        return Ok(());
                    }
                    self.mark(row + 1, col, ROCK);
                    row += 1;
                    state = 3;
                }
                1 => {
                    if self.height(row, col - 1) - self.height(row + 1, col) <= 5
                        || !self.sparse(row, col - 1)
                    {
                        return Ok(());
                    }
                    self.mark(row, col - 1, ROCK);
                    col -= 1;
                    state = 2;
                }
                _ => unreachable!(),
            }
            if !(30..=100).contains(&self.height(row, col)) {
                return Ok(());
            }
        }
        Err(ReliefError::SculptureLimit)
    }
}

pub(super) fn relax(side: usize, height: &mut [u8], terrain: &[u8]) -> Result<usize, ReliefError> {
    const MAX_PASSES: usize = 128;
    for pass in 1..=MAX_PASSES {
        let mut changed = false;
        for col in 2..side {
            for row in 1..side - 1 {
                let center = row * side + col;
                let left = center - 1;
                let south = center + side;
                // Both comparisons use the same original predecessor, even
                // if the first comparison already wrote a new value there.
                let base = i32::from(height[left]);
                let paired_rock =
                    terrain[left] == ROCK && terrain[center] == ROCK && terrain[south] == ROCK;
                let center_limit = if paired_rock && terrain[left - side] == ROCK {
                    23
                } else {
                    7
                };
                let south_limit = if paired_rock && terrain[south - 1] == ROCK {
                    23
                } else {
                    7
                };
                changed |= relax_edge(height, base, left, center, center_limit);
                changed |= relax_edge(height, base, left, south, south_limit);
            }
        }
        if !changed {
            return Ok(pass);
        }
    }
    Err(ReliefError::RelaxationLimit { side })
}

fn relax_mirrored(side: usize, height: &mut [u8]) -> Result<usize, ReliefError> {
    for pass in 1..=128 {
        let mut changed = false;
        for col in 2..side {
            for row in 2..side {
                let centre = row * side + col;
                let northwest = centre - side - 1;
                // Keep the original value across all three ordered writes.
                let base = i32::from(height[northwest]);
                changed |= relax_edge(height, base, northwest, centre - side, 5);
                changed |= relax_edge(height, base, northwest, centre, 5);
                let west = centre - 1;
                let value = i32::from(height[west]);
                if value > base + 5 {
                    height[west] = (base + 5) as u8;
                    changed = true;
                } else if value < base - 5 {
                    // The native pass raises this neighbour in steps of five.
                    height[west] = (value + 5) as u8;
                    changed = true;
                }
            }
        }
        if !changed {
            return Ok(pass);
        }
    }
    Err(ReliefError::RelaxationLimit { side })
}

fn relax_edge(height: &mut [u8], base: i32, left: usize, next: usize, drop_limit: i32) -> bool {
    let value = i32::from(height[next]);
    if value > base + 5 {
        height[next] = (base + 5) as u8;
        true
    } else if value < base - drop_limit {
        height[left] = (value + drop_limit) as u8;
        true
    } else {
        false
    }
}
