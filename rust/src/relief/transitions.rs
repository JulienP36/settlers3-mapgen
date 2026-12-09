//! Continental Classique structural terrain passes immediately after rivers.

use super::{
    player_starts::{index, HEX},
    terrain_grid::TerrainGrid,
};
use crate::preview::terrain_rgb;
use std::collections::VecDeque;

const WATER: u8 = 0x00;
const GRASS: u8 = 0x10;
const ROCK: u8 = 0x20;
const SHORE: u8 = 0x30;
const SNOW: u8 = 0x80;
const TEMP_WATER: u8 = 0xff;
const TEMP_LAND: u8 = 0xfe;

pub struct TransitionTerrain(Vec<u8>);

impl TransitionTerrain {
    pub fn ids(&self) -> &[u8] {
        &self.0
    }

    pub fn rgb(&self) -> Vec<u8> {
        terrain_rgb(&self.0)
    }
}

impl TransitionTerrain {
    pub(super) fn from_ids(ids: Vec<u8>) -> Self {
        Self(ids)
    }

    pub(super) fn normalize_ocean_edge(&mut self, side: usize) {
        self.0[..side].fill(7);
        self.0[side * (side - 1)..].fill(7);
        for row in self.0.chunks_exact_mut(side) {
            row[0] = 7;
            row[side - 1] = 7;
        }
    }

    pub(super) fn into_ids(self) -> Vec<u8> {
        self.0
    }

    pub(super) fn prune_disconnected_rivers(&mut self, side: usize) {
        let river = |terrain: u8| (0x60..=0x63).contains(&terrain);
        let neighbours = |i: usize| {
            let (x, y) = ((i % side) as i32, (i / side) as i32);
            HEX.into_iter()
                .filter_map(move |(dx, dy)| index(side, x + dx, y + dy))
        };
        let mut connected = vec![false; self.0.len()];
        let mut pending = VecDeque::new();
        for (i, &id) in self.0.iter().enumerate() {
            if river(id) && neighbours(i).any(|j| self.0[j] <= 7) {
                connected[i] = true;
                pending.push_back(i);
            }
        }
        while let Some(i) = pending.pop_front() {
            for j in neighbours(i) {
                if !connected[j] && river(self.0[j]) {
                    connected[j] = true;
                    pending.push_back(j);
                }
            }
        }
        for (id, attached) in self.0.iter_mut().zip(connected) {
            if !attached && river(*id) {
                *id = GRASS;
            }
        }
    }
}

pub(super) fn apply(side: usize, terrain: &[u8]) -> TransitionTerrain {
    let mut terrain = TerrainGrid {
        side,
        ids: terrain.to_vec(),
    };

    terrain.replace_touching(WATER, GRASS, TEMP_WATER);
    terrain.replace_touching(GRASS, TEMP_WATER, TEMP_LAND);
    terrain.replace(TEMP_WATER, SHORE);
    terrain.replace(TEMP_LAND, SHORE);

    terrain.replace_touching(WATER, SHORE, TEMP_WATER);
    terrain.replace_touching(WATER, TEMP_WATER, 1);
    for depth in 2..=7 {
        terrain.replace_touching(WATER, depth - 1, depth);
    }
    terrain.replace(WATER, 7);
    terrain.replace(TEMP_WATER, WATER);

    terrain.replace_touching(ROCK, GRASS, 0x11);
    terrain.replace_touching(ROCK, 0x11, 0x21);
    terrain.replace_touching(SNOW, ROCK, 0x23);
    terrain.replace_touching(SNOW, 0x23, 0x81);

    TransitionTerrain(terrain.ids)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shore_and_depth_bands_preserve_the_outer_working_border() {
        let side = 20;
        let mut ids = vec![WATER; side * side];
        for row in 1..side - 1 {
            ids[row * side + 10..(row + 1) * side - 1].fill(GRASS);
        }
        let result = apply(side, &ids);
        let middle = (side / 2) * side;
        assert_eq!(
            &result.ids()[middle..middle + 13],
            &[0, 7, 6, 5, 4, 3, 2, 1, 0, SHORE, SHORE, GRASS, GRASS]
        );
        assert_eq!(&result.ids()[..side], &ids[..side]);
        assert_eq!(result.ids()[middle + side - 1], WATER);
    }
}
