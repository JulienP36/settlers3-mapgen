//! Shared request and final map for the Legacy generation workflow.

use super::{
    select_classic_starts_with_mirror, ClassicRelief, ClassicSlot, IslandCheck, IslandGeometry,
    IslandKind, IslandTerrain, MirrorMode, StartArea,
};
use crate::{export::ExportSlot, Map, CELL_BYTES};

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
pub enum Geography {
    #[default]
    Classic,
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
    pub team: u8,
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
    pub side: usize,
    pub seed: u32,
    pub geography: Geography,
    pub departure: DepartureMode,
    pub mirror: MirrorMode,
    pub players: Vec<PlayerOptions>,
}

pub struct PlayableMap {
    pub map: Map,
    pub slots: Vec<ExportSlot>,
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
            .any(|p| !matches!(p.nation, 0..=3 | 255) || p.team > 20)
        {
            return Err("Les civilisations ou les équipes sont invalides.".into());
        }
        let teams: Vec<_> = self.players.iter().map(|p| p.team).collect();
        let (area, starts, mut checks) = match self.geography {
            Geography::Classic => self.classic(&teams)?,
            Geography::Islands(kind) => {
                if self.mirror != MirrorMode::None
                    || !matches!(
                        self.departure,
                        DepartureMode::Automatic
                            | DepartureMode::Islands
                            | DepartureMode::Spacing
                            | DepartureMode::Teams
                    )
                {
                    return Err("Les îles de ce lot utilisent les départs insulaires et le mode sans miroir.".into());
                }
                let geometry = IslandGeometry::generate(self.side, self.seed, kind, &teams)
                    .map_err(|error| error.to_string())?;
                let terrain =
                    IslandTerrain::generate(&geometry).map_err(|error| error.to_string())?;
                let nations: Vec<_> = self.players.iter().map(|p| p.nation).collect();
                let content = terrain
                    .finish_content(&nations)
                    .map_err(|error| error.to_string())?;
                (
                    content.area,
                    terrain.starts.players.positions,
                    content.checks,
                )
            }
        };
        let slots: Vec<_> = self
            .players
            .iter()
            .zip(&starts)
            .map(|(player, &position)| ExportSlot {
                position,
                nation: player.nation,
                team: player.team,
            })
            .collect();
        if self.geography == Geography::Classic {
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
        };
        Ok(PlayableMap { map, slots, checks })
    }

    fn classic(
        &self,
        teams: &[u8],
    ) -> Result<(StartArea, Vec<Option<(u32, u32)>>, Vec<IslandCheck>), String> {
        if self.departure == DepartureMode::Islands {
            return Err("Le placement insulaire exige un archétype d’îles.".into());
        }
        let grid = ClassicRelief::generate_finished_with_mirror(self.side, self.seed, self.mirror)
            .map_err(|error| error.to_string())?;
        let mut stages = grid.terrain_stages().map_err(|error| error.to_string())?;
        let surface = &mut stages.surface;
        let (content, positions) = match self.departure {
            DepartureMode::Fair => {
                let (content, selection) = surface
                    .finish_content_with_fair_starts(self.seed, teams.len())
                    .map_err(|error| error.to_string())?;
                (content, selection.positions)
            }
            mode => {
                let content = surface.finish_content();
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
