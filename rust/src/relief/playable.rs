//! Shared request and final map for the standard generation workflow.

use super::{
    select_classic_starts_with_mirror, ClassicRelief, ClassicSlot, CustomResources,
    DecorationProfile, IslandCheck, IslandGeometry, IslandKind, IslandTerrain, MirrorMode,
    RiverProfile, StartArea, StartMineralsProfile, StartObjectsProfile, StartSwampProfile,
    StoneProfile, SurfaceTerrain, TerrainFamily, TerrainProfile, TreeProfile,
};
use crate::{
    export::{ExportGoods, ExportSlot},
    Map, CELL_BYTES,
};

pub const SIZES_AND_PLAYERS: [(usize, usize); 9] = [
    (256, 4),
    (320, 6),
    (384, 8),
    (448, 11),
    (512, 15),
    (576, 19),
    (640, 20),
    (704, 20),
    (768, 20),
];

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum EngineMode {
    #[default]
    Classic,
    Upgraded,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum Geography {
    #[default]
    Classic,
    Continental,
    Islands(IslandKind),
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum DepartureMode {
    #[default]
    Automatic,
    Classic,
    Spacing,
    Fair,
    Teams,
    Islands,
}

#[derive(Clone, Copy)]
pub struct PlayerOptions {
    pub nation: u8,
    pub team: i8,
}

impl Default for PlayerOptions {
    fn default() -> Self {
        Self {
            nation: 255,
            team: 0,
        }
    }
}

pub struct MapRequest {
    pub engine: EngineMode,
    pub custom_resources: Option<CustomResources>,
    pub side: usize,
    pub seed: u32,
    pub geography: Geography,
    pub departure: DepartureMode,
    pub mirror: MirrorMode,
    pub players: Vec<PlayerOptions>,
    pub random_team_count: u8,
}

pub struct PlayableMap {
    pub map: Map,
    pub slots: Vec<ExportSlot>,
    pub goods: ExportGoods,
    pub checks: Vec<IslandCheck>,
}

impl MapRequest {
    pub fn generate(&self) -> Result<PlayableMap, String> {
        if let Some(profile) = self.active_custom_resources() {
            profile.validate()?;
            if profile.minerals.occupancy_percent > 0.
                && profile.minerals.shares.iter().all(|&v| v == 0.)
            {
                return Err(
                    "Indiquez au moins une part de minerai ou mettez l’occupation à zéro.".into(),
                );
            }
        }
        if !(0.0..=500.0).contains(&self.river_profile().rate_percent) {
            return Err("Le taux global de rivières doit être compris entre 0 et 500 %.".into());
        }
        let terrain = self.terrain_profile();
        if TerrainFamily::ALL.into_iter().any(|family| {
            let rate = terrain.rate(family);
            let min = if rate.enabled { 1.0 } else { 0.0 };
            !(min..=500.0).contains(&rate.rate_percent)
        }) {
            return Err("Les taux des terrains doivent être compris entre 1 et 500 % quand ils sont actifs.".into());
        }
        if self
            .custom_trees()
            .is_some_and(|profile| !profile.is_valid())
        {
            return Err("Les réglages d’arbres sont hors limites.".into());
        }
        if self
            .custom_stones()
            .is_some_and(|profile| !profile.is_valid())
        {
            return Err("Les réglages des pierres de construction sont hors limites.".into());
        }
        if self
            .custom_resources
            .as_ref()
            .is_some_and(|profile| !profile.decorations.is_valid())
        {
            return Err("Les taux de décoration doivent être compris entre 0 et 500 %.".into());
        }
        if !self.start_swamp().is_valid() {
            return Err("Les réglages du mini-marais de départ sont hors limites.".into());
        }
        if !self.start_objects().is_valid() {
            return Err("Les réglages des objets de départ sont hors limites.".into());
        }
        if !self.start_minerals().is_valid() {
            return Err("Les réglages des zones minérales de départ sont hors limites.".into());
        }
        let players = self.players.len();
        if !SIZES_AND_PLAYERS
            .iter()
            .any(|&(size, limit)| size == self.side && (2..=limit).contains(&players))
        {
            return Err("La taille ou le nombre de joueurs est incompatible avec la carte.".into());
        }
        if self
            .players
            .iter()
            .any(|p| !matches!(p.nation, 0..=3 | 255))
        {
            return Err("Les civilisations ou les équipes sont invalides.".into());
        }
        let requested: Vec<_> = self.players.iter().map(|p| p.team).collect();
        let teams = super::player_teams::resolve(self.seed, &requested, self.random_team_count)?;
        let (area, starts, mut checks) = match self.geography {
            Geography::Islands(kind) => self.islands(kind, &teams)?,
            _ if self.engine == EngineMode::Upgraded => self.upgraded(&teams)?,
            _ => self.continental_map(&teams)?,
        };
        let slots: Vec<_> = self
            .players
            .iter()
            .zip(&starts)
            .zip(teams)
            .map(|((player, &position), team)| ExportSlot {
                position,
                nation: player.nation,
                team,
            })
            .collect();
        if !matches!(self.geography, Geography::Islands(_)) {
            checks.push(IslandCheck {
                label: "Tous les joueurs ont un départ",
                passed: starts.iter().all(Option::is_some),
            });
        }
        let mut interleaved = Vec::with_capacity(self.side * self.side * CELL_BYTES);
        for i in 0..self.side * self.side {
            interleaved.extend([
                area.height()[i],
                area.terrain()[i],
                area.objects()[i],
                area.claims()[i],
                area.access()[i],
                area.resources()[i],
            ]);
        }
        let map = Map {
            version: if slots.iter().any(|s| s.position.is_some() && s.nation == 3) {
                11
            } else {
                10
            },
            side: self.side,
            area: interleaved,
            starts: starts.into_iter().flatten().collect(),
            start_nations: slots
                .iter()
                .filter_map(|slot| slot.position.map(|_| Some(slot.nation)))
                .collect(),
        };
        // The R4 named Continental route uses the explicit geography profile.
        // Classic departure selection still writes its own goods level.
        let goods = if self.engine == EngineMode::Upgraded
            && (self.geography != Geography::Continental
                || self.departure == DepartureMode::Classic)
        {
            ExportGoods::High
        } else {
            ExportGoods::Medium
        };
        Ok(PlayableMap {
            map,
            slots,
            goods,
            checks,
        })
    }

    fn active_custom_resources(&self) -> Option<&CustomResources> {
        self.custom_resources.as_ref().filter(|profile| {
            let preset = CustomResources::preset(self.engine);
            profile.minerals != preset.minerals || profile.fish != preset.fish
        })
    }

    fn river_profile(&self) -> RiverProfile {
        self.custom_resources
            .as_ref()
            .and_then(|profile| profile.rivers)
            .unwrap_or_else(|| RiverProfile::preset(self.geography))
    }

    fn terrain_profile(&self) -> TerrainProfile {
        self.custom_resources.as_ref().map_or_else(
            || TerrainProfile::preset(self.engine),
            |profile| profile.terrains,
        )
    }

    fn decorations(&self) -> DecorationProfile {
        self.custom_resources
            .as_ref()
            .map_or_else(
                || DecorationProfile::preset(self.engine),
                |profile| profile.decorations,
            )
            .with_terrain(self.terrain_profile())
    }

    fn start_minerals(&self) -> StartMineralsProfile {
        self.custom_resources.as_ref().map_or_else(
            || StartMineralsProfile::preset(self.engine),
            |profile| profile.start_minerals,
        )
    }

    fn mineral_shares(&self) -> [f64; 5] {
        self.custom_resources.as_ref().map_or_else(
            || CustomResources::preset(self.engine).minerals.shares,
            |profile| profile.minerals.shares,
        )
    }

    fn start_objects(&self) -> StartObjectsProfile {
        self.custom_resources
            .as_ref()
            .map(|profile| profile.start_objects)
            .unwrap_or_default()
    }

    fn start_swamp(&self) -> StartSwampProfile {
        self.custom_resources
            .as_ref()
            .and_then(|profile| profile.start_swamp)
            .unwrap_or_else(|| StartSwampProfile::preset(self.geography))
    }

    fn custom_trees(&self) -> Option<TreeProfile> {
        self.custom_resources
            .as_ref()
            .map(|config| config.trees)
            .filter(|&profile| {
                profile != TreeProfile::preset(self.engine) || self.decorations().grass_variants
            })
    }

    fn custom_stones(&self) -> Option<StoneProfile> {
        self.custom_resources
            .as_ref()
            .map(|config| config.stones)
            .filter(|&profile| {
                profile != StoneProfile::preset(self.engine) || self.decorations().grass_variants
            })
    }

    fn classic_object_overrides(&self) -> Option<super::content::LegacyObjectOverrides> {
        let trees = self.custom_trees();
        let stones = self.custom_stones();
        let decorations = self.decorations();
        let decorations =
            (decorations != DecorationProfile::preset(self.engine)).then_some(decorations);
        (trees.is_some() || stones.is_some() || decorations.is_some()).then_some(
            super::content::LegacyObjectOverrides {
                seed: self.seed,
                players: self.players.len(),
                trees,
                stones,
                decorations,
            },
        )
    }

    fn classic_resource_override(
        &self,
        terrain: &[u8],
        reserved: Option<&[bool]>,
    ) -> Result<Option<Vec<u8>>, String> {
        self.active_custom_resources()
            .map(|p| {
                p.place(self.side, terrain, reserved, self.seed ^ 0x43555354)
                    .map(|(field, _)| field)
            })
            .transpose()
    }

    fn islands(
        &self,
        kind: IslandKind,
        teams: &[u8],
    ) -> Result<(StartArea, Vec<Option<(u32, u32)>>, Vec<IslandCheck>), String> {
        if self.mirror != MirrorMode::None
            || !matches!(
                self.departure,
                DepartureMode::Automatic
                    | DepartureMode::Islands
                    | DepartureMode::Spacing
                    | DepartureMode::Teams
            )
        {
            return Err(
                "Les îles de ce lot utilisent les départs insulaires et le mode sans miroir."
                    .into(),
            );
        }
        let geometry = IslandGeometry::generate(self.side, self.seed, kind, teams)
            .map_err(|error| error.to_string())?;
        let nations: Vec<_> = self.players.iter().map(|p| p.nation).collect();
        let swamp = self.start_swamp();
        let grass_variants = self.decorations().grass_variants;
        if self.engine == EngineMode::Classic {
            let terrain =
                IslandTerrain::generate_in_stream(&geometry, "starts_bridge", self.river_profile())
                    .map_err(|error| error.to_string())?;
            let mut error = None;
            let content = terrain
                .finish_content_with_resources(
                    &nations,
                    self.terrain_profile(),
                    swamp,
                    grass_variants,
                    self.start_objects(),
                    self.start_minerals(),
                    self.mineral_shares(),
                    self.classic_object_overrides(),
                    |ids, protected| match self.classic_resource_override(ids, Some(protected)) {
                        Ok(field) => field,
                        Err(message) => {
                            error = Some(message);
                            None
                        }
                    },
                )
                .map_err(|error| error.to_string())?;
            if let Some(error) = error {
                return Err(error);
            }
            return Ok((
                content.area,
                terrain.starts.players.positions,
                content.checks,
            ));
        }
        let terrain = IslandTerrain::generate_in_stream(
            &geometry,
            "upgraded_starts_bridge",
            self.river_profile(),
        )
        .map_err(|error| error.to_string())?;
        let mut pr = super::python_random::PythonRandom::from_seed(self.seed);
        let (mut ground, swamp_counts) = super::UpgradedGround::from_islands(
            &terrain,
            &nations,
            &mut pr,
            self.terrain_profile(),
            swamp,
            grass_variants,
            self.start_objects(),
            self.start_minerals(),
            self.mineral_shares(),
        );
        let mut resources = if let Some(p) = self.active_custom_resources() {
            ground.custom_resources(p, &mut pr)?
        } else {
            ground.resources_with_random(&mut pr)?
        };
        let selection = &terrain.starts.players;
        let area = ground.finish_area(
            &mut resources,
            Some(selection),
            teams.len(),
            self.custom_trees(),
            self.custom_stones(),
            self.decorations(),
        );
        super::player_starts::validate_final(&area, selection)
            .map_err(|error| error.to_string())?;
        let (_, mut checks) = terrain.checks(&area, &nations, swamp, &swamp_counts);
        checks.extend(ground.take_start_bonus_checks());
        Ok((area, terrain.starts.players.positions, checks))
    }

    fn upgraded(
        &self,
        teams: &[u8],
    ) -> Result<(StartArea, Vec<Option<(u32, u32)>>, Vec<IslandCheck>), String> {
        let ground = super::UpgradedGround::generate_with_profiles(
            self.side,
            self.seed,
            self.geography,
            self.mirror,
            self.river_profile(),
            self.terrain_profile(),
        )?;
        let mut resources = if let Some(p) = self.active_custom_resources() {
            ground.custom_resources(
                p,
                &mut super::python_random::PythonRandom::from_seed(self.seed),
            )?
        } else {
            ground.resources()?
        };
        let early = if self.departure == DepartureMode::Classic {
            None
        } else {
            Some(ground.departures(&resources, self.departure, teams)?)
        };
        let area = ground.finish_area(
            &mut resources,
            early.as_ref(),
            teams.len(),
            self.custom_trees(),
            self.custom_stones(),
            self.decorations(),
        );

        let positions = if let Some(selection) = early {
            super::player_starts::validate_final(&area, &selection)
                .map_err(|error| error.to_string())?;
            selection.positions
        } else {
            let slots: Vec<_> = self
                .players
                .iter()
                .map(|p| ClassicSlot {
                    nation: p.nation,
                    kind: 1,
                })
                .collect();
            select_classic_starts_with_mirror(area.clone(), self.seed, &slots, 3, self.mirror)
                .map_err(|error| error.to_string())?
                .positions
        };
        let checks = Vec::from(super::island_content::native_checks(&area));
        Ok((area, positions, checks))
    }

    fn continental_surface(&self) -> Result<SurfaceTerrain, String> {
        let (height, rivers, transitions) =
            super::continental_terrain(self.side, self.seed, self.river_profile())?;
        Ok(super::surface::apply_fields(
            self.side,
            &height,
            self.mirror,
            &rivers,
            transitions.ids(),
            &[],
            self.terrain_profile(),
        ))
    }

    fn finish_continental_content(
        &self,
        surface: &mut SurfaceTerrain,
        content: &mut super::NativeContent,
    ) -> Result<(), String> {
        if self.geography == Geography::Continental {
            surface.prune_disconnected_rivers();
        }
        if let Some(resources) = self.classic_resource_override(surface.ids(), None)? {
            content.resources = resources;
        } else if self.geography == Geography::Continental {
            content.resources = self.continental_resources(surface.ids());
        }
        Ok(())
    }

    fn continental_resources(&self, terrain: &[u8]) -> Vec<u8> {
        let reservation = vec![false; terrain.len()];
        super::island_resources::place(self.side, terrain, &reservation, self.seed)
    }

    fn continental_map(
        &self,
        teams: &[u8],
    ) -> Result<(StartArea, Vec<Option<(u32, u32)>>, Vec<IslandCheck>), String> {
        if self.departure == DepartureMode::Islands {
            return Err("Le placement insulaire exige un archétype d’îles.".into());
        }
        let mut surface = if self.geography == Geography::Continental {
            self.continental_surface()?
        } else {
            ClassicRelief::generate_finished_with_mirror(self.side, self.seed, self.mirror)
                .and_then(|grid| {
                    grid.terrain_stages_with_profiles(self.river_profile(), self.terrain_profile())
                })
                .map_err(|error| error.to_string())?
                .surface
        };
        let (content, positions) = match self.departure {
            DepartureMode::Fair => {
                let mut resource_error = None;
                let (mut content, selection) = surface
                    .finish_content_with_fair_resources(
                        self.seed,
                        teams.len(),
                        self.classic_object_overrides(),
                        |terrain, resources| match self.classic_resource_override(terrain, None) {
                            Ok(Some(field)) => *resources = field,
                            Ok(None) if self.geography == Geography::Continental => {
                                *resources = self.continental_resources(terrain)
                            }
                            Ok(None) => {}
                            Err(error) => resource_error = Some(error),
                        },
                    )
                    .map_err(|error| error.to_string())?;
                if let Some(error) = resource_error {
                    return Err(error);
                }
                self.finish_continental_content(&mut surface, &mut content)?;
                (content, selection.positions)
            }
            mode => {
                let mut content =
                    surface.finish_content_with_objects(self.classic_object_overrides());
                self.finish_continental_content(&mut surface, &mut content)?;
                let positions = match mode {
                    DepartureMode::Classic => {
                        let slots: Vec<_> = self
                            .players
                            .iter()
                            .map(|p| ClassicSlot {
                                nation: p.nation,
                                kind: 1,
                            })
                            .collect();
                        surface
                            .start_area(&content)
                            .and_then(|area| {
                                select_classic_starts_with_mirror(
                                    area,
                                    self.seed,
                                    &slots,
                                    2,
                                    self.mirror,
                                )
                            })
                            .map(|selection| selection.positions)
                    }
                    DepartureMode::Teams => surface
                        .team_starts(&content, self.seed, teams)
                        .map(|selection| selection.positions),
                    _ => surface
                        .spacing_starts(&content, self.seed, teams.len())
                        .map(|selection| selection.positions),
                }
                .map_err(|error| error.to_string())?;
                (content, positions)
            }
        };
        let area = surface
            .start_area(&content)
            .map_err(|error| error.to_string())?;
        let checks = Vec::from(super::island_content::native_checks(&area));
        Ok((area, positions, checks))
    }
}
