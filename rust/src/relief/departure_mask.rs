//! Candidate placement on an export-prepared copy of an EDM/MAP Area.
use crate::{
    export::{prepare_editor, ExportError},
    Map,
};

use super::classic_starts::{Footprint, StartArea};

// R4 data/editor_start_rules.json, in editor traversal order.
const OBJECT_SIZES: [u8; 256] = [
    1, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 3, 3, 1,
    3, 3, 3, 1, 1, 1, 1, 1, 1, 1, 1, 3, 3, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 1, 1, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 1,
    1, 65, 1, 129, 1, 193, 1, 2, 1, 66, 1, 130, 1, 194, 1, 3, 1, 67, 1, 131, 1, 195, 1, 4, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1,
];
const OCCUPIED_COUNTS: [usize; 6] = [1, 7, 19, 37, 61, 91];
const OFFSETS: [(i32, i32); 91] = [
    (0, 0),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-2, 0),
    (-2, -1),
    (-2, -2),
    (-1, -2),
    (0, -2),
    (1, -1),
    (2, 0),
    (2, 1),
    (2, 2),
    (1, 2),
    (0, 2),
    (-1, 2),
    (-2, 1),
    (-3, 0),
    (-3, -1),
    (-3, -2),
    (-3, -3),
    (-2, -3),
    (-1, -3),
    (0, -3),
    (1, -2),
    (2, -1),
    (3, 0),
    (3, 1),
    (3, 2),
    (3, 3),
    (2, 3),
    (1, 3),
    (0, 3),
    (-1, 3),
    (-2, 2),
    (-3, 1),
    (-4, 0),
    (-4, -1),
    (-4, -2),
    (-4, -3),
    (-4, -4),
    (-3, -4),
    (-2, -4),
    (-1, -4),
    (0, -4),
    (1, -3),
    (2, -2),
    (3, -1),
    (4, 0),
    (4, 1),
    (4, 2),
    (4, 3),
    (4, 4),
    (3, 4),
    (2, 4),
    (1, 4),
    (0, 4),
    (-1, 4),
    (-2, 3),
    (-3, 2),
    (-4, 1),
    (-5, 0),
    (-5, -1),
    (-5, -2),
    (-5, -3),
    (-5, -4),
    (-5, -5),
    (-4, -5),
    (-3, -5),
    (-2, -5),
    (-1, -5),
    (0, -5),
    (1, -4),
    (2, -3),
    (3, -2),
    (4, -1),
    (5, 0),
    (5, 1),
    (5, 2),
    (5, 3),
    (5, 4),
    (5, 5),
    (4, 5),
    (3, 5),
    (2, 5),
    (1, 5),
    (0, 5),
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DepartureContext {
    #[default]
    Terrain,
    Current,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DepartureNation {
    #[default]
    All,
    Roman,
    Egyptian,
    Asian,
    Amazon,
}

impl DepartureNation {
    fn indices(self) -> &'static [usize] {
        match self {
            Self::All => &[0, 1, 2, 3],
            Self::Roman => &[0],
            Self::Egyptian => &[1],
            Self::Asian => &[2],
            Self::Amazon => &[3],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Admission {
    Neither = 0,
    Editor = 1,
    Game = 2,
    Both = 3,
}

pub struct DepartureMask {
    pub cells: Vec<Admission>,
    pub editor_available: bool,
}

impl DepartureMask {
    pub fn from_map(
        map: &Map,
        nation: DepartureNation,
        context: DepartureContext,
    ) -> Result<Self, ExportError> {
        let side = map.side();
        let mut area = prepared_area(map)?;
        let (mut occupied, known) = occupancy(&area);
        if context == DepartureContext::Terrain {
            for ((flags, &object), (&ground, &covered)) in area
                .access
                .iter_mut()
                .zip(&area.objects)
                .zip(area.terrain.iter().zip(&occupied))
            {
                if covered || object != 0 {
                    *flags &= !1;
                }
                if matches!(ground, 0..=7 | 80 | 81 | 112 | 128 | 129) {
                    *flags |= 1;
                }
            }
            occupied.fill(false);
        }
        let editor_available = known || context == DepartureContext::Terrain;
        let egyptian_editor = nation == DepartureNation::Egyptian;
        let footprints: Vec<_> = nation
            .indices()
            .iter()
            .map(|&i| (i, Footprint::new(i)))
            .collect();
        let mut cells = Vec::with_capacity(side * side);
        for y in 0..side as i32 {
            for x in 0..side as i32 {
                let centre = y as usize * side + x as usize;
                let editor =
                    editor_available && editor_local(&area, &occupied, x, y, egyptian_editor);
                let interior = 15..side as i32 - 15;
                let game = interior.contains(&x)
                    && interior.contains(&y)
                    && footprints.iter().all(|(i, f)| f.fits(&area, centre, *i));
                cells.push(match (editor, game) {
                    (false, false) => Admission::Neither,
                    (true, false) => Admission::Editor,
                    (false, true) => Admission::Game,
                    (true, true) => Admission::Both,
                });
            }
        }
        Ok(Self {
            cells,
            editor_available,
        })
    }
}

pub struct PlacedStartCheck {
    pub slot: usize,
    pub nation: Option<u8>,
    pub position: (u32, u32),
    pub editor_local: Option<bool>,
    pub editor_spacing: bool,
    pub game_exact: Option<bool>,
}

impl PlacedStartCheck {
    pub fn editor(&self) -> Option<bool> {
        self.editor_local.map(|local| local && self.editor_spacing)
    }
}

fn prepared_area(map: &Map) -> Result<StartArea, ExportError> {
    let side = map.side();
    if !(64..=768).contains(&side) {
        return Err(ExportError::InvalidMap);
    }
    let mut prepared = map.area().to_vec();
    for cell in prepared.chunks_exact_mut(6) {
        cell[3] = 255;
    }
    prepare_editor(&mut prepared, side)?;
    StartArea::from_interleaved(side, &prepared).map_err(|_| ExportError::InvalidMap)
}

/// Checks actual slots on the same prepared terrain used by the editor export.
pub fn placed_start_checks(
    map: &Map,
    starts: &[(usize, (u32, u32), Option<u8>)],
) -> Result<Vec<PlacedStartCheck>, ExportError> {
    if starts.is_empty() {
        return Ok(Vec::new());
    }
    let area = prepared_area(map)?;
    let (occupied, editor_known) = occupancy(&area);
    let footprints: [_; 4] = std::array::from_fn(Footprint::new);
    let nations_known = starts
        .iter()
        .all(|(_, _, n)| matches!(n, Some(0..=3 | 255)));
    let interior = 15..map.side() as i32 - 15;
    Ok(starts
        .iter()
        .map(|&(slot, position, nation)| {
            let (x, y) = (position.0 as i32, position.1 as i32);
            let in_bounds = position.0 < map.side() as u32 && position.1 < map.side() as u32;
            let editor_local = (editor_known && in_bounds)
                .then(|| editor_local(&area, &occupied, x, y, nation == Some(1)));
            let editor_spacing = starts.iter().all(|&(other, (px, py), _)| {
                if other == slot {
                    return true;
                }
                let dx = position.0.abs_diff(px);
                let dy = position.1.abs_diff(py);
                dx >= 50 || dy >= 50 || dx * dx + dy * dy >= 2500
            });
            let game_exact = nations_known.then(|| {
                in_bounds && interior.contains(&x) && interior.contains(&y) && {
                    let centre = y as usize * map.side() + x as usize;
                    match nation {
                        Some(n @ 0..=3) => {
                            footprints[usize::from(n)].fits(&area, centre, usize::from(n))
                        }
                        _ => footprints
                            .iter()
                            .enumerate()
                            .all(|(i, f)| f.fits(&area, centre, i)),
                    }
                }
            });
            PlacedStartCheck {
                slot,
                nation,
                position,
                editor_local,
                editor_spacing,
                game_exact,
            }
        })
        .collect())
}

fn occupancy(area: &StartArea) -> (Vec<bool>, bool) {
    let mut occupied = vec![false; area.objects.len()];
    let mut known = true;
    for (i, &object) in area.objects.iter().enumerate() {
        if object == 0 {
            continue;
        }
        let size = usize::from(OBJECT_SIZES[usize::from(object)]);
        let Some(&count) = OCCUPIED_COUNTS.get(size - 1) else {
            known = false;
            continue;
        };
        let (x, y) = ((i % area.side) as i32, (i / area.side) as i32);
        for &(dx, dy) in &OFFSETS[..count] {
            if let Some(cell) = area.index(x + dx, y + dy) {
                occupied[cell] = true;
            }
        }
    }
    (occupied, known)
}

fn editor_local(area: &StartArea, occupied: &[bool], x: i32, y: i32, egyptian: bool) -> bool {
    for &(dx, dy) in &OFFSETS[..70] {
        let Some(i) = area.index(x + dx, y + dy) else {
            // The editor iterator stops advancing at its first out-of-bounds offset.
            break;
        };
        let ground = area.terrain[i];
        let allowed = ground == 16 || (egyptian && matches!(ground, 20 | 64 | 65));
        if !allowed || area.access[i] != 0 || occupied[i] {
            return false;
        }
    }
    true
}
