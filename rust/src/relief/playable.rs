//! Shared request and final map for the standard generation workflow.

use super::{
    select_classic_starts_with_mirror, ClassicRelief, ClassicSlot, IslandCheck, IslandGeometry,
    IslandKind, IslandTerrain, MirrorMode, StartArea, SurfaceTerrain,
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
        if self.engine == EngineMode::Classic {
            let terrain = IslandTerrain::generate(&geometry).map_err(|error| error.to_string())?;
            let content = terrain
                .finish_content(&nations)
                .map_err(|error| error.to_string())?;
            return Ok((
                content.area,
                terrain.starts.players.positions,
                content.checks,
            ));
        }
        let terrain = IslandTerrain::generate_in_stream(&geometry, "upgraded_starts_bridge")
            .map_err(|error| error.to_string())?;
        let mut pr = super::python_random::PythonRandom::from_seed(self.seed);
        let ground = super::UpgradedGround::from_islands(&terrain, &nations, &mut pr);
        let mut resources = ground.resources_with_random(&mut pr)?;
        let selection = &terrain.starts.players;
        let area = ground.finish_area(&mut resources, Some(selection), teams.len());
        super::player_starts::validate_final(&area, selection)
            .map_err(|error| error.to_string())?;
        let (_, checks) = terrain.checks(&area, &nations);
        Ok((area, terrain.starts.players.positions, checks))
    }

    fn upgraded(
        &self,
        teams: &[u8],
    ) -> Result<(StartArea, Vec<Option<(u32, u32)>>, Vec<IslandCheck>), String> {
        let ground =
            super::UpgradedGround::generate(self.side, self.seed, self.geography, self.mirror)?;
        let mut resources = ground.resources()?;
        let early = if self.departure == DepartureMode::Classic {
            None
        } else {
            Some(ground.departures(&resources, self.departure, teams)?)
        };
        let area = ground.finish_area(&mut resources, early.as_ref(), teams.len());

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
        let (height, rivers, transitions) = super::continental_terrain(self.side, self.seed)?;
        Ok(super::surface::apply_fields(
            self.side,
            &height,
            self.mirror,
            &rivers,
            transitions.ids(),
            &[],
        ))
    }

    fn finish_continental_content(
        &self,
        surface: &mut SurfaceTerrain,
        content: &mut super::NativeContent,
    ) {
        if self.geography == Geography::Continental {
            surface.prune_disconnected_rivers();
            content.resources = self.continental_resources(surface.ids());
        }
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
                .and_then(|grid| grid.terrain_stages())
                .map_err(|error| error.to_string())?
                .surface
        };
        let (content, positions) = match self.departure {
            DepartureMode::Fair => {
                let (mut content, selection) = surface
                    .finish_content_with_fair_resources(
                        self.seed,
                        teams.len(),
                        |terrain, resources| {
                            if self.geography == Geography::Continental {
                                *resources = self.continental_resources(terrain);
                            }
                        },
                    )
                    .map_err(|error| error.to_string())?;
                self.finish_continental_content(&mut surface, &mut content);
                (content, selection.positions)
            }
            mode => {
                let mut content = surface.finish_content();
                self.finish_continental_content(&mut surface, &mut content);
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
