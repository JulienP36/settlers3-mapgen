//! Native R4 river routing for Continental Classique, before terrain transitions.

use super::{ClassifiedTerrain, FinishedRelief, NativeRng16, ReliefError};
use crate::preview::terrain_rgb;

const HEX: [(i32, i32); 6] = [(1, 0), (1, 1), (0, 1), (-1, 0), (-1, -1), (0, -1)];
const WATER: u8 = 0;
const GRASS: u8 = 0x10;
const SHORE: u8 = 0x30;
const RIVER: u8 = 0x60;
const RIVER_LAST: u8 = 0x63;
const MOUTH: u8 = 0x0e;
const ACTIVE: u8 = 1;

pub struct RiverTerrain {
    side: usize,
    terrain: Vec<u8>,
    markers: Vec<u8>,
    variants: Vec<u8>,
    pub rng_state: [u16; 3],
    pub systems: usize,
    /// Native path-count sum, including attempts that pass the initial filters.
    pub path_cells: usize,
}

impl RiverTerrain {
    pub fn ids(&self) -> &[u8] {
        &self.terrain
    }

    pub fn markers(&self) -> &[u8] {
        &self.markers
    }

    pub fn variants(&self) -> &[u8] {
        &self.variants
    }

    pub fn rgb(&self) -> Vec<u8> {
        terrain_rgb(&self.terrain)
    }

    pub fn transitions(&self) -> super::TransitionTerrain {
        super::transitions::apply(self.side, &self.terrain)
    }

    pub fn river_cells(&self) -> usize {
        self.terrain.iter().filter(|&&id| is_river(id)).count()
    }
}

pub(super) fn route(
    relief: &FinishedRelief,
    primary: &ClassifiedTerrain,
) -> Result<RiverTerrain, ReliefError> {
    let side = relief.initial.side();
    let area = side * side;
    let [a, b, c] = relief.rng_state;
    let mut rng = NativeRng16 { a, b, c };
    let mut grid = RoutingGrid {
        side,
        heights: relief.relaxed(),
        terrain: primary.ids().to_vec(),
        markers: vec![0; area],
        variants: vec![0; area],
    };
    let mut cursor = 0;
    let mut systems = 0;
    let mut path_cells = 0;
    for _ in 0..4 * area {
        // The native scan visits columns before rows, unlike the stored arrays.
        let start = Cell {
            row: (cursor % side) as i32,
            col: (cursor / side) as i32,
        };
        cursor += 0x97;
        if cursor >= area {
            cursor -= area;
        }
        let margin = 8..=side as i32 - 8;
        if !margin.contains(&start.row) || !margin.contains(&start.col) || rng.next() >= 0x07d0 {
            continue;
        }
        let index = grid
            .index(start)
            .expect("start inside the eight-cell margin");
        let continuation = grid.markers[index] >= 2;
        if !continuation
            && (grid.terrain[index] != WATER
                || grid
                    .window(start)
                    .filter(|&i| grid.terrain[i] < GRASS)
                    .count()
                    <= 25)
        {
            continue;
        }
        let Some(direction) = grid.first_direction(start, index, continuation) else {
            continue;
        };
        if grid.window(start).any(|i| grid.markers[i] >= 8) {
            continue;
        }

        path_cells += grid.trace(start, index, direction, continuation)?;
        systems += 1;
    }
    grid.clean_incompatible_rivers();
    Ok(RiverTerrain {
        side,
        terrain: grid.terrain,
        markers: grid.markers,
        variants: grid.variants,
        rng_state: [rng.a, rng.b, rng.c],
        systems,
        path_cells,
    })
}

fn is_river(terrain: u8) -> bool {
    (RIVER..=RIVER_LAST).contains(&terrain)
}

#[derive(Clone, Copy)]
struct Cell {
    row: i32,
    col: i32,
}

impl Cell {
    fn step(self, direction: usize) -> Self {
        let (row, col) = HEX[direction];
        Self {
            row: self.row + row,
            col: self.col + col,
        }
    }

    fn neighbours(self) -> impl Iterator<Item = Self> {
        (0..HEX.len()).map(move |direction| self.step(direction))
    }

    fn stalled(self, phase: &'static str) -> ReliefError {
        ReliefError::RiverRoute {
            phase,
            row: self.row,
            col: self.col,
        }
    }
}

struct RoutingGrid<'a> {
    side: usize,
    heights: &'a [u8],
    terrain: Vec<u8>,
    markers: Vec<u8>,
    variants: Vec<u8>,
}

impl RoutingGrid<'_> {
    fn index(&self, cell: Cell) -> Option<usize> {
        let active = 0..self.side as i32;
        (active.contains(&cell.row) && active.contains(&cell.col))
            .then(|| cell.row as usize * self.side + cell.col as usize)
    }

    fn window(&self, center: Cell) -> impl Iterator<Item = usize> {
        let side = self.side;
        (center.row - 4..=center.row + 4).flat_map(move |row| {
            (center.col - 4..=center.col + 4).map(move |col| row as usize * side + col as usize)
        })
    }

    fn free_grass(&self, cell: Cell, index: usize) -> bool {
        self.terrain[index] == GRASS
            && self.markers[index] == 0
            && cell
                .neighbours()
                .filter_map(|next| self.index(next))
                .all(|i| self.markers[i] == 0)
    }

    fn first_direction(&mut self, start: Cell, index: usize, continuation: bool) -> Option<usize> {
        let saved = self.markers[index];
        if continuation {
            self.markers[index] = 0;
        }
        let mut best = None;
        for (direction, next) in start.neighbours().enumerate() {
            if let Some(i) = self.index(next) {
                if self.free_grass(next, i)
                    && best.is_none_or(|(_, height)| self.heights[i] > height)
                {
                    best = Some((direction, self.heights[i]));
                }
            }
        }
        self.markers[index] = saved;
        best.map(|(direction, _)| direction)
    }

    fn trace(
        &mut self,
        start: Cell,
        start_index: usize,
        mut heading: usize,
        continuation: bool,
    ) -> Result<usize, ReliefError> {
        if !continuation {
            self.markers[start_index] = ACTIVE;
        }
        let mut current = start.step(heading);
        let mut count = 1;
        let mut offset = 2;
        let mut previous = None;
        let mut repeats = 0;
        for _ in 0..=self.terrain.len() {
            let index = self
                .index(current)
                .ok_or_else(|| start.stalled("tracé amont"))?;
            let height = i32::from(self.heights[index]);
            let mut best_score = 0;
            let mut chosen = None;
            // Scan left, straight, then right. Equality keeps the earlier choice.
            for direction in [(heading + 5) % 6, heading, (heading + 1) % 6] {
                if repeats >= 3 && previous == Some(direction) {
                    continue;
                }
                let candidate = current.step(direction);
                let Some(i) = self.index(candidate) else {
                    continue;
                };
                let candidate_height = i32::from(self.heights[i]);
                if height - candidate_height > 1 || !self.free_grass(candidate, i) {
                    continue;
                }
                let neighbours: i32 = candidate
                    .neighbours()
                    .filter_map(|cell| self.index(cell))
                    .map(|i| i32::from(self.heights[i]))
                    .sum();
                let score = neighbours - 6 * candidate_height + 6 * offset;
                if score > best_score {
                    best_score = score;
                    chosen = Some((direction, candidate, candidate_height));
                }
            }
            count += 1;
            self.markers[index] = ACTIVE;
            if let Some((direction, candidate, candidate_height)) = chosen {
                offset = (candidate_height - height + 1).min(2);
                repeats = if previous == Some(direction) {
                    repeats + 1
                } else {
                    1
                };
                previous = Some(direction);
                heading = direction;
                current = candidate;
                continue;
            }

            if count < if continuation { 7 } else { 16 } {
                self.erase_path(start)?;
            } else {
                self.commit_path(start, continuation)?;
                if continuation {
                    self.widen_downstream(start)?;
                }
            }
            return Ok(count);
        }
        Err(start.stalled("tracé amont"))
    }

    fn next_active(&self, current: Cell) -> Option<usize> {
        current
            .neighbours()
            .enumerate()
            .filter_map(|(direction, next)| {
                self.index(next)
                    .filter(|&i| self.markers[i] == ACTIVE)
                    .map(|_| direction)
            })
            .last()
    }

    fn erase_path(&mut self, start: Cell) -> Result<(), ReliefError> {
        let mut current = start;
        for step in 0..=self.terrain.len() {
            if step != 0 {
                let index = self
                    .index(current)
                    .ok_or_else(|| start.stalled("retour arrière"))?;
                self.markers[index] = 0;
            }
            let Some(direction) = self.next_active(current) else {
                return Ok(());
            };
            current = current.step(direction);
        }
        Err(start.stalled("retour arrière"))
    }

    fn commit_path(&mut self, start: Cell, continuation: bool) -> Result<(), ReliefError> {
        let mut current = start;
        let mut incoming = None;
        for _ in 0..=self.terrain.len() {
            let index = self
                .index(current)
                .ok_or_else(|| start.stalled("marquage"))?;
            self.terrain[index] = RIVER;
            self.markers[index] = match incoming {
                Some(direction) => ((direction + 3) % 6 + 2) as u8,
                None if continuation => self.markers[index] + 6,
                None => MOUTH,
            };
            let Some(direction) = self.next_active(current) else {
                return Ok(());
            };
            current = current.step(direction);
            incoming = Some(direction);
        }
        Err(start.stalled("marquage"))
    }

    fn widen_downstream(&mut self, start: Cell) -> Result<(), ReliefError> {
        let mut current = start;
        for _ in 0..=self.terrain.len() {
            let index = self
                .index(current)
                .ok_or_else(|| start.stalled("élargissement"))?;
            if (RIVER..RIVER_LAST).contains(&self.terrain[index]) {
                self.terrain[index] += 1;
            }
            match self.markers[index] {
                MOUTH => return Ok(()),
                marker @ 2..=13 => current = current.step(usize::from(marker - 2) % 6),
                _ => {
                    self.variants[index] = 1;
                    return Ok(());
                }
            }
        }
        Err(start.stalled("élargissement"))
    }

    fn clean_incompatible_rivers(&mut self) {
        for index in 0..self.terrain.len() {
            if !is_river(self.terrain[index]) {
                continue;
            }
            let cell = Cell {
                row: (index / self.side) as i32,
                col: (index % self.side) as i32,
            };
            let compatible = cell.neighbours().all(|next| {
                self.index(next).is_some_and(|i| {
                    let terrain = self.terrain[i];
                    is_river(terrain) || matches!(terrain, GRASS | SHORE | WATER)
                })
            });
            if !compatible {
                self.terrain[index] = GRASS;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downstream_widening_follows_direction_markers_and_flags_a_missing_link() {
        let side = 4;
        let mut grid = RoutingGrid {
            side,
            heights: &[0; 16],
            terrain: vec![GRASS; 16],
            markers: vec![0; 16],
            variants: vec![0; 16],
        };
        let start = Cell { row: 1, col: 1 };
        let branch = 5;
        let downstream = 9;
        grid.terrain[branch] = RIVER + 1;
        grid.markers[branch] = 8; // Downstream follows direction 0, even on a branch.
        grid.terrain[downstream] = RIVER_LAST;

        grid.widen_downstream(start).unwrap();

        assert_eq!(grid.terrain[branch], RIVER + 2);
        assert_eq!(grid.terrain[downstream], RIVER_LAST);
        assert_eq!(grid.variants.iter().sum::<u8>(), 1);
        assert_eq!(grid.variants[downstream], 1);
    }
}
