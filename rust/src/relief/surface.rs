//! Classic Continental terrain families and variants before native content.

use super::{
    content, terrain_grid::TerrainGrid, EngineMode, MirrorMode, NativeContent, NativeRng16,
    RiverTerrain,
};
use crate::preview::terrain_rgb;

const GRASS: u8 = 0x10;
const ROCK: u8 = 0x20;
const WORK: u8 = 0xf0;
const GRASS_BOUNDARY: u8 = 0xf3;

#[derive(Clone, Copy)]
pub enum TerrainFamily {
    Mud,
    Desert,
    DryGrass,
    Details,
    Swamp,
}

impl TerrainFamily {
    pub const ALL: [Self; 5] = [
        Self::Mud,
        Self::Desert,
        Self::DryGrass,
        Self::Details,
        Self::Swamp,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Mud => "mud",
            Self::Desert => "desert",
            Self::DryGrass => "dry_grass",
            Self::Details => "details",
            Self::Swamp => "swamp",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct TerrainRate {
    pub enabled: bool,
    pub rate_percent: f64,
}

impl TerrainRate {
    pub fn effective(self) -> f64 {
        if self.enabled {
            self.rate_percent
        } else {
            0.0
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct TerrainProfile {
    rates: [TerrainRate; 5],
}

impl TerrainProfile {
    pub fn preset(engine: EngineMode) -> Self {
        let mut profile = Self {
            rates: [TerrainRate {
                enabled: true,
                rate_percent: 100.0,
            }; 5],
        };
        if engine == EngineMode::Upgraded {
            for family in [TerrainFamily::Mud, TerrainFamily::Desert] {
                profile.rate_mut(family).rate_percent = 50.0;
            }
        }
        profile
    }

    pub fn rate(&self, family: TerrainFamily) -> TerrainRate {
        self.rates[family as usize]
    }

    pub fn rate_mut(&mut self, family: TerrainFamily) -> &mut TerrainRate {
        &mut self.rates[family as usize]
    }

    pub(super) fn normalized(mut self, engine: EngineMode) -> Self {
        let preset = Self::preset(engine);
        for family in TerrainFamily::ALL {
            let rate = self.rate_mut(family);
            rate.rate_percent = if rate.rate_percent.is_finite() {
                let min = if rate.enabled { 1.0 } else { 0.0 };
                (rate.rate_percent.clamp(min, 500.0) * 10.0).round_ties_even() / 10.0
            } else {
                preset.rate(family).rate_percent
            };
        }
        self
    }
}

pub struct SurfaceTerrain {
    side: usize,
    ids: Vec<u8>,
    height: Vec<u8>,
    variants: Vec<u8>,
    mirror: MirrorMode,
    pub rng_state: [u16; 3],
    pub detail_hits: [usize; 3],
}

impl SurfaceTerrain {
    pub fn ids(&self) -> &[u8] {
        &self.ids
    }

    pub fn height(&self) -> &[u8] {
        &self.height
    }

    pub fn variants(&self) -> &[u8] {
        &self.variants
    }

    pub fn rgb(&self) -> Vec<u8> {
        terrain_rgb(&self.ids)
    }

    /// Places native content using the working surface and finalizes the coastline.
    pub fn finish_content(&mut self) -> NativeContent {
        self.finish_content_with_objects(None)
    }

    pub(super) fn finish_content_with_objects(
        &mut self,
        custom: Option<content::LegacyObjectOverrides>,
    ) -> NativeContent {
        let mut content = content::place(self.side, &self.ids, self.rng_state, self.mirror, custom);
        self.finalize(&mut content);
        content
    }

    pub fn finish_content_with_fair_starts(
        &mut self,
        seed: u32,
        players: usize,
    ) -> Result<(NativeContent, super::PlayerStarts), super::StartError> {
        self.finish_content_with_fair_resources(seed, players, None, |_, _| {})
    }

    pub(super) fn finish_content_with_fair_resources(
        &mut self,
        seed: u32,
        players: usize,
        custom: Option<content::LegacyObjectOverrides>,
        replace_resources: impl FnOnce(&[u8], &mut Vec<u8>),
    ) -> Result<(NativeContent, super::PlayerStarts), super::StartError> {
        use super::{
            fair_starts,
            player_starts::{dilate, index, START_OFFSETS},
        };

        let side = self.side;
        let mirror = self.mirror;
        let (mut content, selection) = content::place_with_departures(
            side,
            &self.ids,
            self.rng_state,
            mirror,
            custom,
            |resources| {
                let mut height = self.height.clone();
                let mut ids = self.ids.clone();
                let mut resources = resources.to_vec();
                mirror.copy_fields(side, [&mut height, &mut ids, &mut resources]);
                replace_resources(&ids, &mut resources);
                let objects = vec![0; ids.len()];
                let mut area =
                    super::StartArea::generated(side, &height, &ids, &objects, &resources);
                area.height = height;
                let selection = fair_starts::select(&area, seed, players)?;

                let mut reserved = vec![false; ids.len()];
                for &(x, y) in selection.positions.iter().flatten() {
                    for (dx, dy) in START_OFFSETS {
                        if let Some(i) = index(side, x as i32 + dx, y as i32 + dy) {
                            reserved[i] = true;
                        }
                    }
                }
                // Two object-clearance cells and one for the stones' footprint.
                let mut protected = dilate(&reserved, side, 3);
                if mirror.short() {
                    for y in 0..side {
                        for x in 0..side {
                            protected[y * side + x] |=
                                protected[(side - 1 - x) * side + side - 1 - y];
                        }
                    }
                }
                if mirror.long() {
                    for y in 0..side {
                        for x in 0..y {
                            let both = protected[y * side + x] || protected[x * side + y];
                            protected[y * side + x] = both;
                            protected[x * side + y] = both;
                        }
                    }
                }
                Ok((protected, selection))
            },
        )?;
        self.finalize(&mut content);
        super::player_starts::validate_final(&self.start_area(&content)?, &selection)?;
        Ok((content, selection))
    }

    fn finalize(&mut self, content: &mut NativeContent) {
        if self.mirror != MirrorMode::None {
            for (i, variant) in self.variants.iter_mut().enumerate() {
                if self.mirror.reserved(self.side, i) {
                    *variant = 0;
                }
            }
            self.mirror.copy_fields(
                self.side,
                [
                    &mut self.height,
                    &mut self.ids,
                    &mut self.variants,
                    &mut content.objects,
                    &mut content.resources,
                    &mut content.flags,
                ],
            );
        }
        self.normalize_ocean_edge();
    }

    pub(super) fn prune_disconnected_rivers(&mut self) {
        let mut terrain = super::TransitionTerrain::from_ids(std::mem::take(&mut self.ids));
        terrain.prune_disconnected_rivers(self.side);
        self.ids = terrain.into_ids();
    }

    pub fn start_area(
        &self,
        content: &NativeContent,
    ) -> Result<super::StartArea, super::StartError> {
        if self.ids.len() != content.objects().len() {
            return Err(super::StartError::Area);
        }
        let mut area = super::StartArea::generated(
            self.side,
            &self.height,
            &self.ids,
            content.objects(),
            content.resources(),
        );
        content.apply_stone_access(&mut area);
        Ok(area)
    }

    pub fn spacing_starts(
        &self,
        content: &NativeContent,
        seed: u32,
        players: usize,
    ) -> Result<super::PlayerStarts, super::StartError> {
        let area = self.pre_access_start_area(content)?;
        let selection = super::select_spacing_starts(&area, seed, players)?;
        super::player_starts::validate_final(&self.start_area(content)?, &selection)?;
        Ok(selection)
    }

    pub fn team_starts(
        &self,
        content: &NativeContent,
        seed: u32,
        teams: &[u8],
    ) -> Result<super::PlayerStarts, super::StartError> {
        let area = self.pre_access_start_area(content)?;
        let selection = super::team_starts::select(&area, seed, teams)?;
        super::player_starts::validate_final(&self.start_area(content)?, &selection)?;
        Ok(selection)
    }

    fn pre_access_start_area(
        &self,
        content: &NativeContent,
    ) -> Result<super::StartArea, super::StartError> {
        let mut area = self.start_area(content)?;
        // The R4 bridge sees the native Area before the final height and
        // access writes. Occupation is checked from actual objects.
        area.height.copy_from_slice(&self.height);
        area.access.fill(0);
        Ok(area)
    }

    pub fn rgb_with_content(&self, content: &NativeContent) -> Vec<u8> {
        content.rgb(&self.ids)
    }

    /// Applies final ocean depth for the terrain-only diagnostic.
    pub fn normalize_ocean_edge(&mut self) {
        let side = self.side;
        for col in 0..side {
            self.ids[col] = 7;
            self.ids[(side - 1) * side + col] = 7;
            self.height[col] = 0;
            self.height[(side - 1) * side + col] = 0;
        }
        for row in 1..side - 1 {
            self.ids[row * side] = 7;
            self.ids[(row + 1) * side - 1] = 7;
            self.height[row * side] = 0;
            self.height[(row + 1) * side - 1] = 0;
        }
    }
}

#[derive(Clone, Copy)]
struct Family {
    name: TerrainFamily,
    target: u8,
    /// (Brush coefficient, expansion passes), in draw order.
    operations: &'static [(usize, usize)],
    transition: Option<[u8; 2]>,
}

const FAMILIES: [Family; 4] = [
    Family {
        name: TerrainFamily::Desert,
        target: 0x40,
        operations: &[(2, 5), (1, 6)],
        transition: Some([0x14, 0x41]),
    },
    Family {
        name: TerrainFamily::Swamp,
        target: 0x50,
        operations: &[(1, 2), (1, 2), (1, 1)],
        transition: Some([0x15, 0x51]),
    },
    Family {
        name: TerrainFamily::Mud,
        target: 0x90,
        operations: &[(1, 3), (1, 3)],
        transition: Some([0x17, 0x91]),
    },
    Family {
        name: TerrainFamily::DryGrass,
        target: 0x18,
        operations: &[(3, 2), (2, 2), (1, 3)],
        transition: None,
    },
];

pub(super) fn apply_upgraded(
    side: usize,
    height: &[u8],
    mirror: MirrorMode,
    rivers: &RiverTerrain,
    terrain: &[u8],
    protected: &[bool],
    profile: TerrainProfile,
) -> SurfaceTerrain {
    let mut surface = apply_fields(side, height, mirror, rivers, terrain, protected, profile);
    for (i, variant) in surface.variants.iter_mut().enumerate() {
        if mirror.reserved(side, i) {
            *variant = 0;
        }
    }
    mirror.copy_fields(
        side,
        [&mut surface.height, &mut surface.ids, &mut surface.variants],
    );
    surface.normalize_ocean_edge();
    surface
}

pub(super) fn apply_fields(
    side: usize,
    height: &[u8],
    mirror: MirrorMode,
    rivers: &RiverTerrain,
    terrain: &[u8],
    protected: &[bool],
    profile: TerrainProfile,
) -> SurfaceTerrain {
    let mut terrain = TerrainGrid {
        side,
        ids: terrain.to_vec(),
    };
    let [a, b, c] = rivers.rng_state;
    let mut rng = NativeRng16 { a, b, c };
    for family in FAMILIES {
        let rate = profile.rate(family.name).effective();
        if rate > 0.0 {
            apply_family(
                &mut terrain,
                rivers.variants(),
                &mut rng,
                family,
                rate,
                protected,
            );
        }
    }
    let mut variants = rivers.variants().to_vec();
    if mirror != MirrorMode::None {
        for (i, variant) in variants.iter_mut().enumerate() {
            if mirror.reserved(side, i) {
                *variant = 0xff;
            }
        }
    }
    let detail_rate = profile.rate(TerrainFamily::Details).effective();
    let detail_hits = if detail_rate > 0.0 {
        let coefficient = scale_count(2, detail_rate / 100.0);
        [(GRASS, 0x12), (GRASS, 0x13), (ROCK, 0x22)].map(|(from, to)| {
            brush(
                &mut terrain,
                &variants,
                &mut rng,
                from,
                to,
                coefficient,
                protected,
            )
        })
    } else {
        [0; 3]
    };

    SurfaceTerrain {
        side,
        ids: terrain.ids,
        height: height.to_vec(),
        variants,
        mirror,
        rng_state: [rng.a, rng.b, rng.c],
        detail_hits,
    }
}

fn apply_family(
    terrain: &mut TerrainGrid,
    variants: &[u8],
    rng: &mut NativeRng16,
    family: Family,
    rate: f64,
    protected: &[bool],
) {
    let brush_factor = rate / 100.0;
    let expansion_factor = if brush_factor < 1.0 {
        libm::pow(brush_factor, 0.75)
    } else {
        1.0 + ((brush_factor - 1.0) * 0.2).min(0.8)
    };
    protect_grass_boundary(terrain);
    for &(coefficient, expansions) in family.operations {
        brush(
            terrain,
            variants,
            rng,
            GRASS,
            family.target,
            scale_count(coefficient, brush_factor),
            protected,
        );
        for _ in 0..scale_count(expansions, expansion_factor) {
            terrain.replace_touching_except(GRASS, family.target, WORK, protected);
            terrain.replace(WORK, family.target);
        }
    }
    terrain.replace(GRASS_BOUNDARY, GRASS);
    for chance in [80, 60, 40, 20] {
        erode(terrain, rng, family.target, chance, protected);
    }
    if let Some([outer, inner]) = family.transition {
        terrain.replace_touching(family.target, GRASS, outer);
        terrain.replace_touching(family.target, outer, inner);
    }
}

fn scale_count(count: usize, factor: f64) -> usize {
    ((count as f64 * factor).round_ties_even() as usize).max(1)
}

pub(super) fn swamp_footprint_field(seed: u32, radius: i32) -> TerrainGrid {
    let side = 256;
    let mut terrain = TerrainGrid {
        side,
        ids: vec![GRASS; side * side],
    };
    let mut rng = NativeRng16::new(seed);
    // The radius-two preset uses 120%, which rounds each operation count
    // of the native swamp plan back to its unscaled value.
    apply_family(
        &mut terrain,
        &vec![0; side * side],
        &mut rng,
        FAMILIES[1],
        100.0 + 10.0 * f64::from(radius),
        &[],
    );
    terrain
}

fn protect_grass_boundary(terrain: &mut TerrainGrid) {
    let side = terrain.side;
    for row in 1..side - 1 {
        for i in row * side + 1..(row + 1) * side - 1 {
            if terrain.ids[i] == GRASS
                && terrain
                    .neighbours(i)
                    .iter()
                    .any(|&j| !matches!(terrain.ids[j], GRASS | GRASS_BOUNDARY))
            {
                terrain.ids[i] = GRASS_BOUNDARY;
            }
        }
    }
}

fn erode(
    terrain: &mut TerrainGrid,
    rng: &mut NativeRng16,
    target: u8,
    chance: u16,
    protected: &[bool],
) {
    let side = terrain.side;
    // The R4 visits candidates in row-major order. Working IDs never
    // become grass until the pass has consumed all of its draws.
    for row in 1..side - 1 {
        for i in row * side + 1..(row + 1) * side - 1 {
            if terrain.ids[i] == target
                && !protected.get(i).copied().unwrap_or(false)
                && terrain
                    .neighbours(i)
                    .iter()
                    .any(|&j| terrain.ids[j] == GRASS)
                && rng.scaled(100) < chance
            {
                terrain.ids[i] = WORK;
            }
        }
    }
    terrain.replace(WORK, GRASS);
}

fn brush(
    terrain: &mut TerrainGrid,
    variants: &[u8],
    rng: &mut NativeRng16,
    source: u8,
    target: u8,
    coefficient: usize,
    protected: &[bool],
) -> usize {
    let side = terrain.side;
    let n64 = (side + (side & 0x3f)) / 64;
    let mut hits = 0;
    for _ in 0..n64 * n64 * coefficient / 8 {
        let center_row = i32::from(rng.scaled(side as u16));
        let center_col = i32::from(rng.scaled(side as u16));
        for _ in 0..8 {
            let row = center_row + i32::from(rng.next() & 0x1f) - 0x10;
            let col = center_col + i32::from(rng.next() & 0x1f) - 0x10;
            let interior = 1..side as i32 - 1;
            if !interior.contains(&row) || !interior.contains(&col) {
                continue;
            }
            let i = row as usize * side + col as usize;
            if variants[i] == 0
                && !protected.get(i).copied().unwrap_or(false)
                && terrain.ids[i] == source
                && terrain
                    .neighbours(i)
                    .iter()
                    .all(|&j| terrain.ids[j] == source)
            {
                terrain.ids[i] = target;
                hits += 1;
            }
        }
    }
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn final_edge_changes_only_the_perimeter_without_advancing_rng() {
        let mut surface = SurfaceTerrain {
            side: 4,
            ids: vec![GRASS; 16],
            height: vec![13; 16],
            variants: vec![0; 16],
            mirror: MirrorMode::None,
            rng_state: [3, 5, 7],
            detail_hits: [0; 3],
        };
        surface.normalize_ocean_edge();
        assert_eq!(
            surface.ids(),
            &[7, 7, 7, 7, 7, GRASS, GRASS, 7, 7, GRASS, GRASS, 7, 7, 7, 7, 7]
        );
        assert_eq!(
            surface.height(),
            &[0, 0, 0, 0, 0, 13, 13, 0, 0, 13, 13, 0, 0, 0, 0, 0]
        );
        assert_eq!(surface.rng_state, [3, 5, 7]);
    }
}
