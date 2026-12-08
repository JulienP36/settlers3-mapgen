//! Continental Classique structural terrain passes immediately after rivers.

use crate::preview::terrain_rgb;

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

pub(super) fn apply(side: usize, terrain: &[u8]) -> TransitionTerrain {
    let mut terrain = StructuralPass {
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

struct StructuralPass {
    side: usize,
    ids: Vec<u8>,
}

impl StructuralPass {
    fn replace(&mut self, source: u8, target: u8) {
        for row in 1..self.side - 1 {
            let from = row * self.side + 1;
            let to = (row + 1) * self.side - 1;
            for id in &mut self.ids[from..to] {
                if *id == source {
                    *id = target;
                }
            }
        }
    }

    fn replace_touching(&mut self, source: u8, neighbour: u8, target: u8) {
        // The trigger is distinct from both other IDs in each native pass.
        // An in-place write therefore cannot change another cell's eligibility.
        debug_assert_ne!(neighbour, source);
        debug_assert_ne!(neighbour, target);
        let side = self.side;
        for row in 1..side - 1 {
            for i in row * side + 1..(row + 1) * side - 1 {
                if self.ids[i] == source
                    && [i + side, i + side + 1, i + 1, i - side, i - side - 1, i - 1]
                        .into_iter()
                        .any(|j| self.ids[j] == neighbour)
                {
                    self.ids[i] = target;
                }
            }
        }
    }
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
