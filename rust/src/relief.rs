//! Continental Classique relief and surface generation.
//! Arithmetic and traversal order follow the R4 native implementation.

use std::{error::Error, fmt};

mod classic_starts;
mod classify;
mod content;
mod custom_resources;
mod decoration_profile;
mod departure_mask;
mod distance_field;
mod fair_starts;
mod finish;
mod island_bonuses;
mod island_content;
mod island_lakes;
mod island_layout;
mod island_noise;
mod island_relief;
mod island_resources;
mod island_starts;
mod mirror;
mod playable;
mod player_starts;
mod player_teams;
mod python_random;
mod quota_seed;
mod river_policy;
mod rivers;
mod seed_stream;
mod start_minerals;
mod start_objects;
mod stone_profile;
mod surface;
mod team_starts;
mod terrain_grid;
mod transitions;
mod tree_profile;
mod upgraded;
mod upgraded_objects;
mod upgraded_resources;

/// Offsets in the canonical initial claim used by the classic start simulator.
pub fn initial_territory_offsets() -> &'static [(i32, i32)] {
    &content::pattern_bank()[..3500]
}

pub use classic_starts::{
    select_classic_starts, select_classic_starts_with_mirror, ClassicSlot, StartArea, StartError,
    StartSelection,
};
pub use classify::ClassifiedTerrain;
pub use content::{ContentCounts, NativeContent};
pub use custom_resources::{
    CustomResources, DepositVariation, FishProfile, MineralAlgorithm, MineralProfile,
    ResourceReport,
};
pub use decoration_profile::{DecorationFamily, DecorationProfile};
pub use departure_mask::{
    placed_start_checks, Admission, DepartureContext, DepartureMask, DepartureNation,
    PlacedStartCheck,
};
pub use island_bonuses::{StartSwampProfile, SwampShape};
pub use island_content::{IslandCheck, IslandContent, IslandFeatures};
pub use island_layout::{IslandCalibration, IslandError, IslandGeometry, IslandKind};
pub use island_relief::{IslandRelief, IslandReliefError, IslandTerrain};
pub use island_starts::{select_island_starts, IslandStarts};
pub use mirror::{InvalidMirrorMode, MirrorMode};
pub use playable::{
    DepartureMode, EngineMode, Geography, MapRequest, PlayableMap, PlayerOptions, SIZES_AND_PLAYERS,
};
pub use player_starts::{select_spacing_starts, PlayerStarts};
pub use rivers::{RiverAlgorithm, RiverProfile, RiverTerrain};
pub use start_minerals::{
    MineralZoneAllocation, MineralZoneShape, StartMineralsProfile, MAX_CORE_CELLS, MINERAL_KEYS,
};
pub use start_objects::StartObjectsProfile;
pub use stone_profile::StoneProfile;
pub use surface::{SurfaceTerrain, TerrainFamily, TerrainProfile, TerrainRate};
pub use transitions::TransitionTerrain;
pub use tree_profile::{ForestProfile, SaplingPlacement, SaplingProfile, TreeProfile};
pub use upgraded::{UpgradedGround, UpgradedObjects, UpgradedResources};

const MAX_SIDE: usize = 768;
const COARSE_STEP: usize = 64;
const SCALES: [usize; 6] = [32, 16, 8, 4, 2, 1];

#[derive(Debug)]
pub struct InvalidSide;

impl fmt::Display for InvalidSide {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "La taille doit être un multiple de 64 entre 64 et 768")
    }
}

impl Error for InvalidSide {}

#[derive(Debug)]
pub struct ClassicRelief {
    seed: u32,
    side: usize,
    raw: Vec<u8>,
    normalized: Vec<u8>,
}

impl ClassicRelief {
    pub fn generate(side: usize, seed: u32) -> Result<Self, InvalidSide> {
        Self::generate_initial(side, seed).map(|(relief, _)| relief)
    }

    pub fn generate_finished(side: usize, seed: u32) -> Result<FinishedRelief, ReliefError> {
        Self::generate_finished_with_mirror(side, seed, MirrorMode::None)
    }

    pub fn generate_finished_with_mirror(
        side: usize,
        seed: u32,
        mirror: MirrorMode,
    ) -> Result<FinishedRelief, ReliefError> {
        let (relief, rng) = Self::generate_initial(side, seed).map_err(ReliefError::InvalidSide)?;
        finish::finish(relief, rng, mirror)
    }

    fn generate_initial(side: usize, seed: u32) -> Result<(Self, NativeRng16), InvalidSide> {
        if side == 0 || side > MAX_SIDE || side % COARSE_STEP != 0 {
            return Err(InvalidSide);
        }

        let mut rng = NativeRng16::new(seed);
        let mut raw = vec![0; side * side];
        seed_coarse(&mut raw, side, &mut rng);
        for scale in SCALES {
            refine(&mut raw, side, scale, &mut rng);
        }
        let normalized = raw.iter().map(|value| value.saturating_sub(30)).collect();
        Ok((
            Self {
                seed,
                side,
                raw,
                normalized,
            },
            rng,
        ))
    }

    pub fn side(&self) -> usize {
        self.side
    }

    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    pub fn normalized(&self) -> &[u8] {
        &self.normalized
    }
}

#[derive(Debug)]
pub enum ReliefError {
    InvalidSide(InvalidSide),
    SculptureLimit,
    RelaxationLimit {
        side: usize,
    },
    RiverRoute {
        phase: &'static str,
        row: i32,
        col: i32,
    },
}

impl fmt::Display for ReliefError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSide(error) => error.fmt(out),
            Self::SculptureLimit => {
                write!(out, "La sculpture native dépasse sa limite de parcours")
            }
            Self::RiverRoute { phase, row, col } => {
                write!(out, "Routage natif interrompu ({phase}, case {col},{row})")
            }
            Self::RelaxationLimit { side } => {
                write!(
                    out,
                    "La relaxation native ne converge pas pour {side} × {side}"
                )
            }
        }
    }
}

impl Error for ReliefError {}

#[derive(Debug)]
pub struct FinishedRelief {
    pub initial: ClassicRelief,
    pub mirror: MirrorMode,
    sculpted: Vec<u8>,
    relaxed: Vec<u8>,
    terrain: Vec<u8>,
    pub passes: usize,
    pub rng_state: [u16; 3],
}

pub struct TerrainStages {
    pub primary: ClassifiedTerrain,
    pub rivers: RiverTerrain,
    pub transitions: TransitionTerrain,
    pub surface: SurfaceTerrain,
}

impl FinishedRelief {
    /// The surface is ready for content placement, with the working ocean edge.
    pub fn terrain_stages(&self) -> Result<TerrainStages, ReliefError> {
        self.terrain_stages_with_profiles(
            RiverProfile::preset(Geography::Classic),
            TerrainProfile::preset(EngineMode::Classic),
        )
    }

    fn terrain_stages_with_profiles(
        &self,
        profile: RiverProfile,
        terrain: TerrainProfile,
    ) -> Result<TerrainStages, ReliefError> {
        let (primary, rivers) = self.route_rivers_with_profile(profile)?;
        let transitions = rivers.transitions();
        let mut surface = surface::apply_fields(
            self.initial.side(),
            self.relaxed(),
            self.mirror,
            &rivers,
            transitions.ids(),
            &[],
            terrain,
        );
        if profile.algorithm == RiverAlgorithm::Improved {
            surface.prune_disconnected_rivers();
        }
        Ok(TerrainStages {
            primary,
            rivers,
            transitions,
            surface,
        })
    }

    pub fn sculpted(&self) -> &[u8] {
        &self.sculpted
    }

    pub fn relaxed(&self) -> &[u8] {
        &self.relaxed
    }

    /// Temporary terrain before classification.
    pub fn terrain(&self) -> &[u8] {
        &self.terrain
    }

    pub fn route_rivers(&self) -> Result<(ClassifiedTerrain, RiverTerrain), ReliefError> {
        self.route_rivers_with_profile(RiverProfile::preset(Geography::Classic))
    }

    fn route_rivers_with_profile(
        &self,
        profile: RiverProfile,
    ) -> Result<(ClassifiedTerrain, RiverTerrain), ReliefError> {
        let primary = self.classify();
        let rivers = rivers::route(self, &primary, profile)?;
        Ok((primary, rivers))
    }

    pub fn classify(&self) -> ClassifiedTerrain {
        classify::terrain(self.initial.side(), &self.relaxed, &self.terrain)
    }
}

fn continental_terrain(
    side: usize,
    seed: u32,
    profile: RiverProfile,
) -> Result<(Vec<u8>, RiverTerrain, TransitionTerrain), String> {
    let layout = IslandGeometry::continental(side, seed).map_err(|error| error.to_string())?;
    let relief = IslandRelief::generate(&layout).map_err(|error| error.to_string())?;
    let primary =
        classify::island_terrain(side, &relief.height, &relief.labels, &layout.calibration);
    let rivers = rivers::route_continental(side, &relief.height, &primary, seed, profile)
        .map_err(|error| error.to_string())?;
    let mut transitions = rivers.transitions();
    transitions.prune_disconnected_rivers(side);
    Ok((relief.height, rivers, transitions))
}

struct NativeRng16 {
    a: u16,
    b: u16,
    c: u16,
}

impl NativeRng16 {
    fn new(seed: u32) -> Self {
        let a = seed as u16;
        Self {
            a,
            b: a.wrapping_add(1000),
            c: a.wrapping_add(2000),
        }
    }

    fn scaled(&mut self, span: u16) -> u16 {
        ((u32::from(self.next()) * u32::from(span)) >> 16) as u16
    }

    fn next(&mut self) -> u16 {
        let sum_ab = self.a.wrapping_add(self.b);
        let sum_bc = self.b.wrapping_add(self.c);
        self.a = sum_ab ^ self.c;
        self.b = (self.b ^ sum_bc).rotate_right(1);
        self.c = sum_bc.rotate_right(1);
        self.a
    }
}

fn seed_coarse(field: &mut [u8], side: usize, rng: &mut NativeRng16) {
    // The column-major traversal is part of the RNG contract. The grid
    // itself stays row-major, as in the other native map fields.
    for col in (COARSE_STEP..side).step_by(COARSE_STEP) {
        for row in (COARSE_STEP..side).step_by(COARSE_STEP) {
            let from_border = row.min(col).min(side - row).min(side - col);
            let (span, low) = if from_border <= 64 {
                (120, 0)
            } else if from_border <= 128 {
                (250, 0)
            } else {
                (200, 50)
            };
            field[row * side + col] = (low + rng.scaled(span)) as u8;
        }
    }
}

fn midpoint(first: u8, second: u8, delta: u16, forced_zero: bool, rng: &mut NativeRng16) -> u8 {
    // A forced zero still consumes its draw, including on the map border.
    if forced_zero {
        return rng.scaled(0) as u8;
    }
    let middle = (u16::from(first) + u16::from(second)) >> 1;
    let low = middle.saturating_sub(delta);
    let high = (middle + delta).min(255);
    (low + rng.scaled(high - low)) as u8
}

fn refine(field: &mut [u8], side: usize, scale: usize, rng: &mut NativeRng16) {
    let step = scale * 2;
    let last = side - 1;
    let delta = (110 * scale as u16) >> 6;
    for col in (0..side).step_by(step) {
        let end_col = (col + step).min(last);
        let touches_column_edge = col == 0 || end_col == last;
        for row in (0..side).step_by(step) {
            let end_row = (row + step).min(last);
            let touches_row_edge = row == 0 || end_row == last;
            let top_left = field[row * side + col];

            field[(row + scale) * side + col] = midpoint(
                top_left,
                field[end_row * side + col],
                delta,
                col == 0 || (scale <= 16 && touches_row_edge),
                rng,
            );
            field[row * side + col + scale] = midpoint(
                top_left,
                field[row * side + end_col],
                delta,
                row == 0 || (scale <= 16 && touches_column_edge),
                rng,
            );
            field[(row + scale) * side + col + scale] = midpoint(
                top_left,
                field[end_row * side + end_col],
                delta,
                scale <= 16 && (touches_row_edge || touches_column_edge),
                rng,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_rng_matches_r4_at_every_relief_scale() {
        let side = 768;
        let mut field = vec![0; side * side];
        let mut rng = NativeRng16::new(2026101010);
        seed_coarse(&mut field, side, &mut rng);
        assert_eq!((rng.a, rng.b, rng.c), (13170, 54997, 24994));
        let expected = [
            (6804, 13538, 46302),
            (49639, 18706, 40102),
            (11222, 32657, 51643),
            (62972, 19513, 33849),
            (15966, 44882, 30485),
            (52922, 39309, 38167),
        ];
        for (scale, reference) in SCALES.into_iter().zip(expected) {
            refine(&mut field, side, scale, &mut rng);
            assert_eq!((rng.a, rng.b, rng.c), reference, "scale {scale}");
        }
    }

    #[test]
    fn refuses_sizes_outside_native_geometry() {
        for side in [0, 1, 63, 65, 769, 832, usize::MAX] {
            assert!(ClassicRelief::generate(side, 0).is_err(), "side {side}");
        }
    }
}
