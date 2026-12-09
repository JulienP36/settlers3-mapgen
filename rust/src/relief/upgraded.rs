//! Ground and resource passes of the standard R4 Upgraded generator.

use super::{
    continental_terrain, python_random::PythonRandom, seed_stream::SeedStream, surface,
    upgraded_objects::ObjectPass, upgraded_resources, ClassicRelief, DepartureMode, Geography,
    MirrorMode, PlayerStarts, StartArea, SurfaceTerrain,
};

pub struct UpgradedGround {
    pub surface: SurfaceTerrain,
    side: usize,
    seed: u32,
    geography: Geography,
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
        let surface = match geography {
            Geography::Classic => {
                let relief = ClassicRelief::generate_finished_with_mirror(side, seed, mirror)
                    .map_err(|error| error.to_string())?;
                let (_, rivers) = relief.route_rivers().map_err(|error| error.to_string())?;
                let transitions = rivers.transitions();
                surface::apply_upgraded(side, relief.relaxed(), mirror, &rivers, transitions.ids())
            }
            Geography::Continental => {
                let (height, rivers, transitions) = continental_terrain(side, seed)?;
                let mut surface =
                    surface::apply_upgraded(side, &height, mirror, &rivers, transitions.ids());
                surface.prune_disconnected_rivers();
                surface
            }
            Geography::Islands(_) => {
                return Err("Surface Amélioré avec îles à traiter avec les bonus de départ.".into())
            }
        };
        Ok(Self {
            surface,
            side,
            seed,
            geography,
        })
    }

    /// Return the mineral pass and the combined resource field for inspection.
    pub fn resources(&self) -> Result<UpgradedResources, String> {
        let mut rng = SeedStream::from_seed(self.seed);
        let mut pr = PythonRandom::from_seed(self.seed);
        let minerals =
            upgraded_resources::place_minerals(self.side, self.surface.ids(), &mut rng, &mut pr)?;
        let mut with_fish = minerals.clone();
        upgraded_resources::place_fish(self.side, self.surface.ids(), &mut with_fish, &mut rng);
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
        let mut pass = ObjectPass::new(self.side, self.seed, self.surface.ids(), starts);
        pass.trees(&mut resources.rng, self.geography == Geography::Continental);
        let trees = pass.objects.clone();
        pass.decorate(&mut resources.rng, players);
        let decorated = pass.objects.clone();
        let stone_access = pass.stones(&mut resources.rng);
        UpgradedObjects {
            trees,
            decorated,
            final_objects: pass.objects,
            stone_access,
        }
    }
}
