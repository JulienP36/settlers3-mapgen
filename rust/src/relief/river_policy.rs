//! Improved river scoring on the frozen HEX6 geography of each routing pass.

use std::collections::VecDeque;

use super::rivers::{Cell, RoutingGrid};

pub(super) struct RiverPolicy {
    seed: u32,
    near_water: Vec<bool>,
    length_scales: Vec<f64>,
    side: usize,
    history: VecDeque<Cell>,
    map_scale: f64,
    local_scale: f64,
    mouth_target: f64,
    mouths: usize,
    continuation: bool,
}

impl RiverPolicy {
    pub(super) fn new(grid: &RoutingGrid<'_>, seed: u32, rate: u16) -> Self {
        let side = grid.side;
        let map_scale = side as f64 / 512.0;
        let near_water = (0..grid.terrain.len())
            .map(|i| grid.neighbours(i).any(|j| grid.terrain[j] <= 7))
            .collect();
        let mut length_scales = vec![map_scale; grid.terrain.len()];
        let mut seen: Vec<_> = grid.terrain.iter().map(|&id| id <= 7).collect();
        let land = seen.iter().filter(|&&b| !b).count();
        let mut component = Vec::new();
        for first in 0..seen.len() {
            if seen[first] {
                continue;
            }
            seen[first] = true;
            component.push(first);
            let mut cursor = 0;
            while cursor < component.len() {
                for j in grid.neighbours(component[cursor]) {
                    if !seen[j] {
                        seen[j] = true;
                        component.push(j);
                    }
                }
                cursor += 1;
            }
            let scale = (component.len() as f64 / (0.14 * 512.0 * 512.0))
                .sqrt()
                .clamp(0.35_f64.min(map_scale), map_scale);
            for j in component.drain(..) {
                length_scales[j] = scale;
            }
        }
        let mouth_target =
            0.30 * land as f64 / side as f64 * libm::pow(map_scale, 1.3) * f64::from(rate) / 100.0;
        Self {
            seed,
            near_water,
            length_scales,
            side,
            history: VecDeque::with_capacity(12),
            map_scale,
            local_scale: map_scale,
            mouth_target,
            mouths: 0,
            continuation: false,
        }
    }

    pub(super) fn proposal(&self, native: u16) -> u16 {
        (f64::from(native) * self.map_scale.max(1.0)).round_ties_even() as u16
    }

    pub(super) fn mouth_threshold(&self, proposal: u16) -> u16 {
        if self.mouth_target <= 0.0 {
            return 0;
        }
        let pressure = ((self.mouths as f64 / self.mouth_target - 0.8) / 0.4).max(0.0);
        (f64::from(proposal) * (1.0 - pressure).max(0.0)).round_ties_even() as u16
    }

    pub(super) fn inland(&self, index: usize) -> bool {
        !self.near_water[index]
    }

    pub(super) fn rank(&self, cell: Cell, phase: usize, direction: usize) -> (u32, usize) {
        let mut value = self.seed
            ^ (cell.row as u32).wrapping_mul(0x9e3779b1)
            ^ (cell.col as u32).wrapping_mul(0x85ebca77)
            ^ (phase as u32).wrapping_mul(0xc2b2ae3d)
            ^ ((direction + 1) as u32).wrapping_mul(0x27d4eb2f);
        value ^= value >> 16;
        value = value.wrapping_mul(0x7feb352d);
        value ^= value >> 15;
        value = value.wrapping_mul(0x846ca68b);
        value ^= value >> 16;
        (value, direction)
    }

    pub(super) fn start(&mut self, cell: Cell, continuation: bool) {
        self.history.clear();
        self.history.push_back(cell);
        self.continuation = continuation;
        self.local_scale = self.length_scales[cell.row as usize * self.side + cell.col as usize];
    }

    pub(super) fn advance(&mut self, cell: Cell) {
        if self.history.len() == 12 {
            self.history.pop_front();
        }
        self.history.push_back(cell);
    }

    pub(super) fn commit(&mut self, continuation: bool) {
        self.mouths += usize::from(!continuation);
    }

    pub(super) fn score(&self, native: i32, cell: Cell, index: usize, length: usize) -> i32 {
        if !self.inland(index) {
            return 0;
        }
        let mut score = native;
        if self.history.len() >= 8 {
            let origin = self.history[0];
            let (dr, dc) = (cell.row - origin.row, cell.col - origin.col);
            let efficiency =
                f64::from(dr * dr + dc * dc - dr * dc).sqrt() / self.history.len() as f64;
            score -= (8.0 * ((efficiency - 0.75) / 0.25).max(0.0)).round_ties_even() as i32;
        }
        let onset = ((if self.continuation { 16.0 } else { 24.0 }) * self.local_scale)
            .round_ties_even() as usize;
        score -= (length.saturating_sub(onset) as f64 / (2.0 * self.local_scale)) as i32;
        score.max(0)
    }
}
