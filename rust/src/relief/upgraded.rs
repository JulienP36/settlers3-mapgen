//! Ground and resource passes of the standard R4 Upgraded generator.

use super::{
    continental_terrain,
    custom_resources::{self, CustomResources, MineralAlgorithm},
    python_random::PythonRandom,
    seed_stream::SeedStream,
    start_minerals::{self, MineralLayer},
    start_objects::{self, StartObjectLayer},
    surface,
    upgraded_objects::ObjectPass,
    upgraded_resources, ClassicRelief, DecorationProfile, DepartureMode, EngineMode, Geography,
    IslandCheck, IslandTerrain, MirrorMode, PlayerStarts, RiverAlgorithm, RiverProfile, StartArea,
    StartMineralsProfile, StartObjectsProfile, StartSwampProfile, StoneProfile, SurfaceTerrain,
    TerrainProfile, TreeProfile,
};

pub struct UpgradedGround {
    pub surface: SurfaceTerrain,
    side: usize,
    seed: u32,
    geography: Geography,
    reservation: Option<Vec<bool>>,
    start_objects: StartObjectLayer,
    start_minerals: MineralLayer,
}

pub struct UpgradedResources {
    pub minerals: Vec<u8>,
    pub with_fish: Vec<u8>,
    rng: SeedStream,
}

pub struct UpgradedObjects {
    pub trees: Vec<u8>,
    pub decorated: Vec<u8>,
    pub final_objects: Vec<u8>,
    pub(super) stone_access: Vec<bool>,
}

impl UpgradedGround {
    /// Build the standard non-island surface before player starts and objects.
    pub fn generate(
        side: usize,
        seed: u32,
        geography: Geography,
        mirror: MirrorMode,
    ) -> Result<Self, String> {
        Self::generate_with_profiles(
            side,
            seed,
            geography,
            mirror,
            RiverProfile::preset(geography),
            TerrainProfile::preset(EngineMode::Upgraded),
        )
    }

    pub(super) fn generate_with_profiles(
        side: usize,
        seed: u32,
        geography: Geography,
        mirror: MirrorMode,
        profile: RiverProfile,
        terrain: TerrainProfile,
    ) -> Result<Self, String> {
        let surface = match geography {
            Geography::Classic => {
                let relief = ClassicRelief::generate_finished_with_mirror(side, seed, mirror)
                    .map_err(|error| error.to_string())?;
                let (_, rivers) = relief
                    .route_rivers_with_profile(profile)
                    .map_err(|error| error.to_string())?;
                let transitions = rivers.transitions();
                let mut surface = surface::apply_upgraded(
                    side,
                    relief.relaxed(),
                    mirror,
                    &rivers,
                    transitions.ids(),
                    &[],
                    terrain,
                );
                if profile.algorithm == RiverAlgorithm::Improved {
                    surface.prune_disconnected_rivers();
                }
                surface
            }
            Geography::Continental => {
                let (height, rivers, transitions) = continental_terrain(side, seed, profile)?;
                let mut surface = surface::apply_upgraded(
                    side,
                    &height,
                    mirror,
                    &rivers,
                    transitions.ids(),
                    &[],
                    terrain,
                );
                surface.prune_disconnected_rivers();
                surface
            }
            Geography::Islands(_) => {
                return Err("Utilisez la génération avec joueurs pour un archétype d’îles.".into())
            }
        };
        Ok(Self {
            surface,
            side,
            seed,
            geography,
            reservation: None,
            start_objects: StartObjectLayer::default(),
            start_minerals: MineralLayer::default(),
        })
    }

    /// Resume the upgraded surface after placing the preset mini-swamps.
    pub(super) fn from_islands(
        island: &IslandTerrain,
        nations: &[u8],
        pr: &mut PythonRandom,
        terrain: TerrainProfile,
        swamp: StartSwampProfile,
        grass_variants: bool,
        start_objects_profile: StartObjectsProfile,
        start_minerals_profile: StartMineralsProfile,
        shares: [f64; 5],
    ) -> (Self, Vec<usize>) {
        use super::{
            island_bonuses::paint_with_rng,
            player_starts::{index, START_OFFSETS},
        };

        let side = island.side;
        let mut ids = island.transitions.ids().to_vec();
        let positions = &island.starts.players.positions;
        let (mut reservation, counts) = paint_with_rng(
            side,
            &mut ids,
            positions,
            nations,
            pr,
            swamp,
            grass_variants,
        );
        let start_minerals = start_minerals::plan(
            side,
            &mut ids,
            positions,
            &mut reservation,
            island.seed,
            swamp,
            start_minerals_profile,
            shares,
            grass_variants,
        );
        let mut protected = reservation.clone();
        for &(x, y) in positions.iter().flatten() {
            for (dx, dy) in START_OFFSETS {
                if let Some(i) = index(side, x as i32 + dx, y as i32 + dy) {
                    protected[i] = true;
                }
            }
        }
        let mut surface = surface::apply_upgraded(
            side,
            &island.relief.height,
            MirrorMode::None,
            &island.rivers,
            &ids,
            &protected,
            terrain,
        );
        surface.prune_disconnected_rivers();
        let start_objects = start_objects::plan(
            side,
            surface.ids(),
            positions,
            &reservation,
            island.seed,
            swamp,
            start_objects_profile,
            grass_variants,
        );
        (
            Self {
                surface,
                side,
                seed: island.seed,
                geography: Geography::Islands(island.kind),
                reservation: Some(reservation),
                start_objects,
                start_minerals,
            },
            counts,
        )
    }

    pub(super) fn take_start_bonus_checks(&mut self) -> Vec<IslandCheck> {
        let mut checks = std::mem::take(&mut self.start_objects.checks);
        checks.append(&mut self.start_minerals.checks);
        checks
    }

    /// Return the mineral pass and the combined resource field for inspection.
    pub fn resources(&self) -> Result<UpgradedResources, String> {
        self.resources_with_random(&mut PythonRandom::from_seed(self.seed))
    }

    pub(super) fn resources_with_random(
        &self,
        pr: &mut PythonRandom,
    ) -> Result<UpgradedResources, String> {
        let mut rng = SeedStream::from_seed(self.seed);
        let reservation = self.reservation.as_deref();
        let minerals = upgraded_resources::place_minerals(
            self.side,
            self.surface.ids(),
            &mut rng,
            pr,
            reservation,
        )?;
        let mut with_fish = minerals.clone();
        upgraded_resources::place_fish(
            self.side,
            self.surface.ids(),
            &mut with_fish,
            &mut rng,
            reservation,
        );
        Ok(UpgradedResources {
            minerals,
            with_fish,
            rng,
        })
    }

    pub(super) fn custom_resources(
        &self,
        profile: &CustomResources,
        pr: &mut PythonRandom,
    ) -> Result<UpgradedResources, String> {
        let mut rng = SeedStream::from_seed(self.seed);
        let reservation = self.reservation.as_deref();
        let terrain = self.surface.ids();
        let minerals = if profile.minerals.algorithm == MineralAlgorithm::Upgraded {
            upgraded_resources::place_minerals_with_profile(
                self.side,
                terrain,
                &mut rng,
                pr,
                reservation,
                Some(&profile.minerals),
            )?
        } else {
            profile
                .mineral_pass(self.side, terrain, reservation, true, &mut rng)?
                .0
        };
        let mut with_fish = minerals.clone();
        custom_resources::fish(
            self.side,
            terrain,
            reservation,
            &profile.fish,
            &mut with_fish,
            &mut rng,
        );
        Ok(UpgradedResources {
            minerals,
            with_fish,
            rng,
        })
    }

    /// Select standard departures scheduled before object placement.
    pub fn departures(
        &self,
        resources: &UpgradedResources,
        mode: DepartureMode,
        teams: &[u8],
    ) -> Result<PlayerStarts, String> {
        let objects = vec![0; self.surface.ids().len()];
        let mut area = StartArea::generated(
            self.side,
            self.surface.height(),
            self.surface.ids(),
            &objects,
            &resources.with_fish,
        );
        let selection = if mode == DepartureMode::Fair {
            super::fair_starts::select(&area, self.seed, teams.len())
        } else {
            // The spacing and team bridge sees the raw terrain before the access pass.
            area.height.copy_from_slice(self.surface.height());
            area.access.fill(0);
            let stream = "upgraded_starts_bridge";
            match mode {
                DepartureMode::Automatic | DepartureMode::Spacing => {
                    super::player_starts::select_spacing_starts_in_stream(
                        &area,
                        self.seed,
                        teams.len(),
                        stream,
                    )
                }
                DepartureMode::Teams => {
                    super::team_starts::select_in_stream(&area, self.seed, teams, stream)
                }
                DepartureMode::Classic => {
                    return Err("Les départs Classique sont sélectionnés après les objets.".into())
                }
                DepartureMode::Islands => {
                    return Err("Le placement insulaire exige un archétype d’îles.".into())
                }
                DepartureMode::Fair => unreachable!(),
            }
        };
        selection.map_err(|error| error.to_string())
    }

    /// Place the standard forest and decorative layers in the continuing resource stream.
    pub fn objects(
        &self,
        resources: &mut UpgradedResources,
        starts: Option<&PlayerStarts>,
        players: usize,
    ) -> UpgradedObjects {
        self.objects_with_profiles(
            resources,
            starts,
            players,
            None,
            None,
            DecorationProfile::preset(EngineMode::Upgraded),
        )
    }

    fn objects_with_profiles(
        &self,
        resources: &mut UpgradedResources,
        starts: Option<&PlayerStarts>,
        players: usize,
        trees: Option<TreeProfile>,
        stones: Option<StoneProfile>,
        decorations: DecorationProfile,
    ) -> UpgradedObjects {
        let mut pass = ObjectPass::new(
            self.side,
            self.seed,
            self.surface.ids(),
            starts,
            self.reservation.as_deref(),
        );
        pass.set_grass_variants(decorations.grass_variants);
        pass.seed_start_objects(&self.start_objects);
        if let Some(profile) = trees {
            pass.custom_trees(&mut resources.rng, profile, EngineMode::Upgraded, players);
        } else {
            pass.trees(&mut resources.rng, self.geography != Geography::Classic);
        }
        let trees = pass.objects.clone();
        pass.decorate(
            &mut resources.rng,
            players,
            decorations,
            EngineMode::Upgraded,
        );
        let decorated = pass.objects.clone();
        let mut stone_access =
            pass.stones(&mut resources.rng, EngineMode::Upgraded, players, stones);
        for &i in &self.start_objects.stone_access {
            stone_access[i] = true;
        }
        UpgradedObjects {
            trees,
            decorated,
            final_objects: pass.objects,
            stone_access,
        }
    }

    pub(super) fn finish_area(
        &self,
        resources: &mut UpgradedResources,
        starts: Option<&PlayerStarts>,
        players: usize,
        trees: Option<TreeProfile>,
        stones: Option<StoneProfile>,
        decorations: DecorationProfile,
    ) -> StartArea {
        let objects =
            self.objects_with_profiles(resources, starts, players, trees, stones, decorations);
        self.start_minerals.write_to(&mut resources.with_fish);
        let mut area = StartArea::generated(
            self.side,
            self.surface.height(),
            self.surface.ids(),
            &objects.final_objects,
            &resources.with_fish,
        );
        for (access, reserved) in area.access.iter_mut().zip(objects.stone_access) {
            *access |= u8::from(reserved);
        }
        area
    }
}
