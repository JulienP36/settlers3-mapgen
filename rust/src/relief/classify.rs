//! Primary terrain classification for the R4 Classique preset.
//! Coast transitions, rivers and terrain-family passes follow this stage.

const WATER_THRESHOLD: u8 = 0;
const MOUNTAIN_THRESHOLD: u8 = 140;
const SNOW_THRESHOLD: u8 = 190;

const WATER: u8 = 0x00;
const GRASS: u8 = 0x10;
const ROCK: u8 = 0x20;
const SCULPTURE: u8 = 0x70;
const SNOW: u8 = 0x80;

pub struct ClassifiedTerrain(Vec<u8>);

impl ClassifiedTerrain {
    pub fn ids(&self) -> &[u8] {
        &self.0
    }

    /// The base-map palette, before objects, in row-major RGB.
    pub fn rgb(&self) -> Vec<u8> {
        self.0
            .iter()
            .flat_map(|&terrain| crate::preview::terrain_color(terrain))
            .collect()
    }
}

pub(super) fn terrain(side: usize, height: &[u8], temporary: &[u8]) -> ClassifiedTerrain {
    let mut terrain = temporary.to_vec();
    for row in 1..side - 1 {
        let interior = row * side + 1..(row + 1) * side - 1;
        for (&height, terrain) in height[interior.clone()].iter().zip(&mut terrain[interior]) {
            if *terrain == SCULPTURE {
                continue;
            }
            *terrain = match height {
                WATER_THRESHOLD => WATER,
                ..MOUNTAIN_THRESHOLD => GRASS,
                ..SNOW_THRESHOLD => ROCK,
                _ => SNOW,
            };
        }
    }
    ClassifiedTerrain(terrain)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_thresholds_keep_the_sculpture_and_leave_the_border_untouched() {
        let side = 9;
        let mut height = vec![255; side * side];
        let mut temporary = vec![WATER; side * side];
        temporary[0] = 0xf0;
        temporary[15] = SCULPTURE;
        height[10..=16].copy_from_slice(&[0, 1, 139, 140, 189, 190, 190]);

        let terrain = terrain(side, &height, &temporary);
        assert_eq!(
            &terrain.ids()[9..18],
            &[WATER, WATER, GRASS, GRASS, ROCK, ROCK, SCULPTURE, SNOW, WATER]
        );
        assert_eq!(&terrain.ids()[0..9], &temporary[0..9]);
        assert_eq!(&terrain.ids()[72..81], &temporary[72..81]);
        assert_eq!(terrain.rgb().len(), side * side * 3);
    }
}
