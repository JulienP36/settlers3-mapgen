//! Final surface and content for the island presets in Legacy mode.

use super::{
    content,
    island_bonuses::{components, paint},
    island_resources,
    player_starts::{dilate, index, validate_final, HEX, START_OFFSETS},
    start_minerals, start_objects, CustomResources, EngineMode, Geography, IslandKind,
    IslandTerrain, MirrorMode, NativeContent, StartArea, StartError, StartMineralsProfile,
    StartObjectsProfile, StartSwampProfile, TerrainProfile,
};

#[derive(Default)]
pub struct IslandFeatures {
    pub mountain_cells: usize,
    pub swamp_cells: usize,
    pub river_cells: usize,
}

pub struct IslandContent {
    pub area: StartArea,
    pub content: NativeContent,
    pub surface_rng: [u16; 3],
    pub swamp_cells_by_slot: Vec<usize>,
    pub features: Vec<IslandFeatures>,
    pub checks: Vec<IslandCheck>,
    pub bonus_reservation: Vec<bool>,
}

pub struct IslandCheck {
    pub label: &'static str,
    pub passed: bool,
}

impl IslandContent {
    pub fn rgb(&self) -> Vec<u8> {
        self.content.rgb(self.area.terrain())
    }
}

impl IslandTerrain {
    /// Completes the built-in Legacy profile using its single mini-swamp package.
    pub fn finish_content(&self, nations: &[u8]) -> Result<IslandContent, StartError> {
        self.finish_content_with_resources(
            nations,
            TerrainProfile::preset(EngineMode::Classic),
            StartSwampProfile::preset(Geography::Islands(self.kind)),
            false,
            StartObjectsProfile::default(),
            StartMineralsProfile::preset(EngineMode::Classic),
            CustomResources::preset(EngineMode::Classic).minerals.shares,
            None,
            |_, _| None,
        )
    }

    pub(super) fn finish_content_with_resources(
        &self,
        nations: &[u8],
        profile: TerrainProfile,
        swamp: StartSwampProfile,
        grass_variants: bool,
        start_objects_profile: StartObjectsProfile,
        start_minerals_profile: StartMineralsProfile,
        shares: [f64; 5],
        custom: Option<content::LegacyObjectOverrides>,
        resources: impl FnOnce(&[u8], &[bool]) -> Option<Vec<u8>>,
    ) -> Result<IslandContent, StartError> {
        let positions = &self.starts.players.positions;
        if nations.len() != positions.len() || nations.iter().any(|&id| !matches!(id, 0..=3 | 255))
        {
            return Err(StartError::Slots);
        }
        let side = self.side;
        let mut terrain = self.transitions.ids().to_vec();
        let (mut bonus_reservation, swamp_cells_by_slot) = paint(
            side,
            &mut terrain,
            positions,
            nations,
            self.seed,
            swamp,
            grass_variants,
        );
        let minerals = start_minerals::plan(
            side,
            &mut terrain,
            positions,
            &mut bonus_reservation,
            self.seed,
            swamp,
            start_minerals_profile,
            shares,
            grass_variants,
        );
        let mut starts = vec![false; terrain.len()];
        for &(x, y) in positions.iter().flatten() {
            for (dx, dy) in START_OFFSETS {
                if let Some(i) = index(side, x as i32 + dx, y as i32 + dy) {
                    starts[i] = true;
                }
            }
        }
        let terrain_reserved: Vec<_> = starts
            .iter()
            .zip(&bonus_reservation)
            .map(|(&start, &bonus)| start || bonus)
            .collect();
        let mut objects_reserved = dilate(&starts, side, 2);
        for (blocked, &bonus) in objects_reserved.iter_mut().zip(&bonus_reservation) {
            *blocked |= bonus;
        }
        let surface = super::surface::apply_fields(
            side,
            &self.relief.height,
            MirrorMode::None,
            &self.rivers,
            &terrain,
            &terrain_reserved,
            profile,
        );
        let mut resources = resources(surface.ids(), &bonus_reservation).unwrap_or_else(|| {
            island_resources::place(side, surface.ids(), &bonus_reservation, self.seed)
        });
        minerals.write_to(&mut resources);
        let bonus = start_objects::plan(
            side,
            surface.ids(),
            positions,
            &bonus_reservation,
            self.seed,
            swamp,
            start_objects_profile,
            grass_variants,
        );
        let content = content::place_island_objects(
            side,
            surface.ids(),
            surface.rng_state,
            objects_reserved,
            resources,
            custom,
            &bonus,
        );
        let mut final_terrain = super::TransitionTerrain::from_ids(surface.ids().to_vec());
        final_terrain.prune_disconnected_rivers(side);
        let mut area = StartArea::generated(
            side,
            surface.height(),
            final_terrain.ids(),
            content.objects(),
            content.resources(),
        );
        content.apply_stone_access(&mut area);
        validate_final(&area, &self.starts.players)?;
        let (features, mut checks) = self.checks(&area, nations, swamp, &swamp_cells_by_slot);
        checks.extend(bonus.checks);
        checks.extend(minerals.checks);
        Ok(IslandContent {
            area,
            content,
            surface_rng: surface.rng_state,
            swamp_cells_by_slot,
            features,
            checks,
            bonus_reservation,
        })
    }
    pub(super) fn checks(
        &self,
        area: &StartArea,
        nations: &[u8],
        swamp: StartSwampProfile,
        swamp_counts: &[usize],
    ) -> (Vec<IslandFeatures>, Vec<IslandCheck>) {
        let side = self.side;
        let positions = &self.starts.players.positions;
        let mut features: Vec<_> = (0..self.player_labels.iter().copied().max().unwrap_or(0))
            .map(|_| IslandFeatures::default())
            .collect();
        for (&label, &id) in self.relief.labels.iter().zip(area.terrain()) {
            if label == 0 {
                continue;
            }
            let item = &mut features[usize::from(label - 1)];
            item.mountain_cells += usize::from(matches!(id, 17 | 32..=35 | 128 | 129));
            item.swamp_cells += usize::from(matches!(id, 21 | 80 | 81));
            item.river_cells += usize::from(matches!(id, 96..=99));
        }
        let grouped = validate_islands(
            side,
            area.terrain(),
            positions,
            &self.player_labels,
            self.kind,
        );
        let mut required_swamps = vec![false; features.len()];
        for (slot, &position) in positions.iter().enumerate() {
            if position.is_some() && matches!(nations[slot], 2 | 255) {
                required_swamps[usize::from(self.player_labels[slot] - 1)] = true;
            }
        }
        let mut checks = Vec::from(native_checks(area));
        checks.extend([
            IslandCheck {
                label: "Départs dégagés et espacés",
                passed: starts_spaced(positions),
            },
            IslandCheck {
                label: "Tous les joueurs ont un départ",
                passed: positions.iter().all(Option::is_some),
            },
            IslandCheck {
                label: "Départs sur les îles prévues",
                passed: grouped,
            },
            IslandCheck {
                label: "Relief montagneux sur chaque île",
                passed: features.iter().all(|island| island.mountain_cells != 0),
            },
        ]);
        if swamp.enabled {
            let passed =
                if swamp == StartSwampProfile::preset(Geography::Islands(self.kind)) {
                    features
                        .iter()
                        .zip(required_swamps)
                        .all(|(island, required)| !required || island.swamp_cells != 0)
                } else {
                    positions.iter().zip(nations).zip(swamp_counts).all(
                        |((pos, nation), &count)| {
                            pos.is_none() || !matches!(nation, 2 | 255) || count > 0
                        },
                    )
                };
            checks.push(IslandCheck {
                label: "Marais sur les îles avec bonus actif",
                passed,
            });
        }
        if self.require_rivers {
            checks.push(IslandCheck {
                label: "Rivière sur chaque île",
                passed: features.iter().all(|island| island.river_cells != 0),
            });
        }
        (features, checks)
    }
}

fn validate_islands(
    side: usize,
    terrain: &[u8],
    positions: &[Option<(u32, u32)>],
    labels: &[u8],
    kind: IslandKind,
) -> bool {
    let ground = terrain.iter().map(|&id| id > 7).collect::<Vec<_>>();
    let mut land = vec![0; terrain.len()];
    let mut mass_count = 0;
    components(side, &ground, |cells| {
        mass_count += 1;
        for &i in cells.iter() {
            land[i] = mass_count;
        }
    });
    let count = usize::from(labels.iter().copied().max().unwrap_or(0));
    if kind != IslandKind::Teams && mass_count != count {
        return false;
    }
    let mut component_group = vec![0; mass_count + 1];
    let mut seen = vec![false; count];
    for (&position, &label) in positions.iter().zip(labels) {
        let Some((x, y)) = position else { continue };
        let mass = land[y as usize * side + x as usize];
        if mass == 0 || component_group[mass] != 0 && component_group[mass] != label {
            return false;
        }
        component_group[mass] = label;
        seen[usize::from(label - 1)] = true;
    }
    seen.into_iter().all(|placed| placed)
}

fn starts_spaced(positions: &[Option<(u32, u32)>]) -> bool {
    for (i, &(x, y)) in positions.iter().flatten().enumerate() {
        if positions
            .iter()
            .flatten()
            .take(i)
            .any(|&(px, py)| x.abs_diff(px).pow(2) + y.abs_diff(py).pow(2) < 50 * 50)
        {
            return false;
        }
    }
    true
}

pub(super) fn native_checks(area: &StartArea) -> [IslandCheck; 5] {
    let terrain = area.terrain();
    let side = area.side;
    let mut edge = true;
    let mut ids = true;
    let mut resources = true;
    let mut objects = true;
    let mut hydro = true;
    let mut river = vec![false; terrain.len()];
    let mut river_mouth = river.clone();
    for (i, &id) in terrain.iter().enumerate() {
        let (x, y) = (i % side, i / side);
        let water = id <= 7;
        let object = area.objects()[i];
        let stock = area.resources()[i];
        let access = area.access()[i];
        if x == 0 || y == 0 || x + 1 == side || y + 1 == side {
            edge &= id == 7 && area.height()[i] == 0;
        }
        ids &= matches!(id, 0..=7 | 0x10..=0x15 | 0x17 | 0x18 | 0x20..=0x23 | 0x30
            | 0x40 | 0x41 | 0x50 | 0x51 | 0x60..=0x63 | 0x70 | 0x80 | 0x81 | 0x90 | 0x91);
        resources &= match stock {
            0 => true,
            1..=15 => water,
            _ => matches!(id, 0x20..=0x23 | 0x80 | 0x81) && (stock & 0x0f) != 0,
        };
        objects &= match object {
            0 => true,
            111..=114 => id == 7 && access == 1,
            _ => {
                !water
                    && !matches!(id, 17 | 32..=35 | 128 | 129)
                    && access == u8::from(object != 127)
            }
        };
        hydro &= (!water || (area.height()[i] == 0 && access == 1))
            && (!matches!(id, 0x80 | 0x81 | 0x70) || access == 1);
        if matches!(id, 96..=99) {
            river[i] = true;
            for (dx, dy) in HEX {
                if let Some(j) = index(side, x as i32 + dx, y as i32 + dy) {
                    let neighbor = terrain[j];
                    hydro &= matches!(neighbor, 0..=7 | 16 | 48 | 96..=99);
                    river_mouth[i] |= matches!(neighbor, 0..=7 | 48);
                } else {
                    hydro = false;
                }
            }
        }
    }
    components(side, &river, |cells| {
        hydro &= cells.iter().any(|&i| river_mouth[i])
    });
    [
        IslandCheck {
            label: "Bordure extérieure en eau profonde",
            passed: edge,
        },
        IslandCheck {
            label: "Identifiants de terrain valides",
            passed: ids,
        },
        IslandCheck {
            label: "Minerais en montagne et poissons en eau",
            passed: resources,
        },
        IslandCheck {
            label: "Supports et accès des objets",
            passed: objects,
        },
        IslandCheck {
            label: "Rivières reliées et accès du terrain",
            passed: hydro,
        },
    ]
}
