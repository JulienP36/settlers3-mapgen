//! Native static objects, mountain deposits and fish for Classique.

use std::sync::OnceLock;

use super::{
    start_objects::StartObjectLayer,
    upgraded_objects::{replaces_legacy_decoration_id, ObjectPass, STONE_FOOTPRINT},
    DecorationProfile, MirrorMode, NativeRng16, StartArea, StoneProfile, TreeProfile,
};
use crate::preview::color;

type Offset = (i32, i32);
const HEX: [Offset; 6] = [(1, 0), (1, 1), (0, 1), (-1, 0), (-1, -1), (0, -1)];

// Source terrain, inclusive object IDs, density, flag mode, collision pattern size.
const FIXED: [Placement; 20] = [
    Placement::new(0x10, 1, 1, 1, 2, 19),
    Placement::new(0x10, 2, 12, 1, 0, 7),
    Placement::new(0x10, 13, 20, 1, 2, 7),
    Placement::new(0x10, 34, 34, 1, 2, 19),
    Placement::new(0x10, 21, 28, 1, 0, 7),
    Placement::new(0x10, 35, 42, 1, 0, 7),
    Placement::new(0x10, 50, 61, 1, 0, 7),
    Placement::new(0x10, 68, 77, 1, 1, 19),
    Placement::new(0x10, 80, 81, 9, 1, 19),
    Placement::new(0x10, 115, 126, 1, 2, 19),
    Placement::new(0x10, 127, 127, 1, 0, 7),
    Placement::new(0x30, 29, 30, 5, 2, 7),
    Placement::new(0x30, 31, 31, 5, 0, 7),
    Placement::new(0x30, 32, 33, 5, 2, 7),
    Placement::new(0x40, 43, 44, 3, 1, 19),
    Placement::new(0x40, 45, 47, 6, 1, 7),
    Placement::new(0x40, 48, 48, 6, 0, 7),
    Placement::new(0x40, 49, 49, 3, 0, 7),
    Placement::new(0x40, 78, 79, 1, 1, 19),
    Placement::new(0x50, 62, 67, 150, 0, 7),
];

const RANGED: [Placement; 8] = [
    Placement::new(0x10, 68, 69, 11, 1, 19),
    Placement::new(0x10, 70, 71, 11, 1, 19),
    Placement::new(0x10, 72, 73, 11, 1, 19),
    Placement::new(0x10, 74, 75, 11, 1, 19),
    Placement::new(0x10, 76, 77, 11, 1, 19),
    Placement::new(0x40, 78, 79, 11, 1, 19),
    Placement::new(0x10, 80, 81, 11, 1, 19),
    Placement::new(0x10, 115, 126, 55, 2, 19),
];

const MINERALS: [(u8, usize); 5] = [(0x50, 30), (0x40, 20), (0x30, 60), (0x20, 100), (0x10, 300)];

#[derive(Clone, Copy)]
struct Placement {
    terrain: u8,
    first_id: u8,
    last_id: u8,
    density: usize,
    flag_mode: u8,
    collision_cells: usize,
}

impl Placement {
    const fn new(
        terrain: u8,
        first_id: u8,
        last_id: u8,
        density: usize,
        flag_mode: u8,
        collision_cells: usize,
    ) -> Self {
        Self {
            terrain,
            first_id,
            last_id,
            density,
            flag_mode,
            collision_cells,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct LegacyObjectOverrides {
    pub(super) seed: u32,
    pub(super) players: usize,
    pub(super) trees: Option<TreeProfile>,
    pub(super) stones: Option<StoneProfile>,
    pub(super) decorations: Option<DecorationProfile>,
}

#[derive(Default)]
pub struct ContentCounts {
    pub fixed_attempts: usize,
    pub fixed_objects: usize,
    pub ranged_attempts: usize,
    pub ranged_objects: usize,
    /// Deposit cells in the order 0x50, 0x40, 0x30, 0x20, 0x10.
    pub mineral_cells: [usize; 5],
    pub fish_writes: usize,
    pub fish_cells: usize,
}

pub struct NativeContent {
    pub(super) objects: Vec<u8>,
    pub(super) flags: Vec<u8>,
    pub(super) resources: Vec<u8>,
    pub counts: ContentCounts,
    custom_stones: bool,
    bonus_stone_access: Vec<usize>,
    pub rng_state: [u16; 3],
}

impl NativeContent {
    pub fn objects(&self) -> &[u8] {
        &self.objects
    }

    pub fn flags(&self) -> &[u8] {
        &self.flags
    }

    /// The upper nibble is the kind and the lower nibble is the stock.
    /// Fish have a zero upper nibble and positive stock.
    pub fn resources(&self) -> &[u8] {
        &self.resources
    }

    pub(super) fn apply_stone_access(&self, area: &mut StartArea) {
        for &i in &self.bonus_stone_access {
            area.access[i] = 1;
        }
        if !self.custom_stones {
            return;
        }
        let side = area.side;
        for (i, &id) in self.objects.iter().enumerate() {
            if (115..=126).contains(&id) {
                let (x, y) = ((i % side) as i32, (i / side) as i32);
                for (dx, dy) in STONE_FOOTPRINT {
                    if let Some(cell) = super::player_starts::index(side, x + dx, y + dy) {
                        area.access[cell] = 1;
                    }
                }
            }
        }
    }

    pub(super) fn rgb(&self, terrain: &[u8]) -> Vec<u8> {
        assert_eq!(terrain.len(), self.objects.len());
        terrain
            .iter()
            .zip(&self.objects)
            .flat_map(|(&ground, &object)| color(ground, object))
            .collect()
    }
}

pub(super) fn pattern_bank() -> &'static [Offset] {
    static BANK: OnceLock<Vec<Offset>> = OnceLock::new();
    BANK.get_or_init(|| {
        let mut candidates: Vec<Offset> = (1..)
            .flat_map(|u| (0..u).map(move |v| (u, v)))
            .take(5000)
            .collect();
        // Preserve the triangular enumeration order when scores tie.
        candidates.sort_by_key(|&(u, v)| 2500 * (2 * u - v).pow(2) + 7569 * v.pow(2));
        let mut bank = Vec::with_capacity(19_999);
        bank.push((0, 0));
        for (u, v) in candidates.into_iter().take(3333) {
            bank.extend([
                (u, v),
                (u - v, u),
                (-v, u - v),
                (-u, -v),
                (v - u, -u),
                (v, v - u),
            ]);
        }
        bank
    })
}

struct ContentPass<'a> {
    side: i32,
    mirror: MirrorMode,
    terrain: &'a [u8],
    bank: &'static [Offset],
    rng: NativeRng16,
    result: NativeContent,
    protected: Vec<bool>,
    live_collision: Option<Vec<bool>>,
}

impl ContentPass<'_> {
    fn index(&self, row: i32, col: i32) -> Option<usize> {
        ((0..self.side).contains(&row) && (0..self.side).contains(&col))
            .then(|| (row * self.side + col) as usize)
    }

    fn interior(&self, row: i32, col: i32) -> bool {
        (1..self.side - 1).contains(&row) && (1..self.side - 1).contains(&col)
    }

    fn origin(&mut self, margin: i32) -> Offset {
        let span = (self.side - margin * 2) as u16;
        (
            margin + i32::from(self.rng.scaled(span)),
            margin + i32::from(self.rng.scaled(span)),
        )
    }

    fn object_slot(&self, row: i32, col: i32, placement: Placement) -> Option<usize> {
        // The centre and all six neighbours must have exactly the source ID.
        if !self.interior(row, col) {
            return None;
        }
        let centre = (row * self.side + col) as usize;
        if self.terrain[centre] != placement.terrain
            || HEX.iter().any(|&(dr, dc)| {
                self.terrain[((row + dr) * self.side + col + dc) as usize] != placement.terrain
            })
        {
            return None;
        }
        let collision = self.bank[..placement.collision_cells]
            .iter()
            .filter_map(|&(dr, dc)| self.index(row + dr, col + dc))
            .any(|i| {
                self.result.objects[i] != 0
                    || self.result.flags[i] & 1 != 0
                    || self.mirror.reserved(self.side as usize, i)
                    || self.protected.get(i).copied().unwrap_or(false)
                    || self.live_collision.as_ref().is_some_and(|mask| mask[i])
            });
        (!collision).then_some(centre)
    }

    fn put_object(&mut self, centre: usize, id: u8, flag: u8) {
        self.result.objects[centre] = id;
        if let Some(mask) = &mut self.live_collision {
            let row = centre as i32 / self.side;
            let col = centre as i32 % self.side;
            for dy in -2..=2 {
                for dx in -2..=2 {
                    if super::player_starts::hex_distance((dx, dy), (0, 0)) <= 2 {
                        if let Some(i) =
                            super::player_starts::index(self.side as usize, col + dx, row + dy)
                        {
                            mask[i] = true;
                        }
                    }
                }
            }
        }
        if flag > 0 {
            self.result.flags[centre] |= 1;
        }
        if flag == 2 {
            let centre = centre as i32;
            for (dr, dc) in HEX {
                self.result.flags[(centre + dr * self.side + dc) as usize] |= 1;
            }
        }
    }

    fn place_objects(&mut self, area: usize, custom: Option<LegacyObjectOverrides>) {
        self.place_static(area, custom);
        let Some(custom) = custom else { return };
        self.result.custom_stones = custom.stones.is_some();
        let side = self.side as usize;
        let protected: Vec<_> = (0..self.terrain.len())
            .map(|i| {
                let (row, col) = (i / side, i % side);
                !self.interior(row as i32, col as i32)
                || self.protected.get(i).copied().unwrap_or(false)
                // Leave room between a tree and its mirrored copy.
                || (self.mirror.long() && row.abs_diff(col) < 2)
                || (self.mirror.short() && (row + col).abs_diff(side - 1) < if custom.stones.is_some() { 4 } else { 3 })
            })
            .collect();
        let collision = self
            .result
            .flags
            .iter()
            .zip(&protected)
            .map(|(&flag, &reserved)| flag & 1 != 0 || reserved)
            .collect();
        ObjectPass::legacy_objects(
            side,
            self.terrain,
            &protected,
            collision,
            &mut self.result.objects,
            custom,
        );
        for (&id, flag) in self.result.objects.iter().zip(&mut self.result.flags) {
            if matches!(id, 68..=81 | 84) {
                *flag |= 1;
            }
        }
    }

    fn place_static(&mut self, area_blocks: usize, custom: Option<LegacyObjectOverrides>) {
        let replaces = |id| {
            custom.is_some_and(|profile| {
                (profile.trees.is_some() && matches!(id, 68..=81))
                    || (profile.stones.is_some() && matches!(id, 115..=127))
                    || profile
                        .decorations
                        .is_some_and(|decor| replaces_legacy_decoration_id(id, decor))
            })
        };
        self.place_fixed(area_blocks, replaces);
        self.place_ranged(area_blocks, replaces);
    }

    fn place_fixed(&mut self, area_blocks: usize, replaces: impl Fn(u8) -> bool) {
        for placement in FIXED {
            let attempts = area_blocks * placement.density / 2;
            for id in placement.first_id..=placement.last_id {
                if replaces(id) {
                    continue;
                }
                self.result.counts.fixed_attempts += attempts;
                for _ in 0..attempts {
                    let (row, col) = self.origin(1);
                    if let Some(i) = self.object_slot(row, col, placement) {
                        self.put_object(i, id, placement.flag_mode);
                        self.result.counts.fixed_objects += 1;
                    }
                }
            }
        }
    }

    fn place_ranged(&mut self, area_blocks: usize, replaces: impl Fn(u8) -> bool) {
        for placement in RANGED {
            if replaces(placement.first_id) {
                continue;
            }
            for _ in 0..area_blocks * placement.density / 16 {
                let (base_row, base_col) = self.origin(1);
                let length = (self.rng.next() & 0x0f) + 4;
                self.result.counts.ranged_attempts += usize::from(length);
                for _ in 0..length {
                    let (dr, dc) = self.bank[usize::from(self.rng.next() & 0x01ff)];
                    if let Some(i) = self.object_slot(base_row + dr, base_col + dc, placement) {
                        // Only an accepted candidate draws its object ID.
                        let span = u16::from(placement.last_id - placement.first_id) + 1;
                        let id = placement.first_id + self.rng.scaled(span) as u8;
                        self.put_object(i, id, placement.flag_mode);
                        self.result.counts.ranged_objects += 1;
                    }
                }
            }
        }
    }

    fn place_minerals(&mut self, area_blocks: usize) {
        for (family_index, (family, coefficient)) in MINERALS.into_iter().enumerate() {
            for _ in 0..area_blocks * coefficient / 8 {
                let (base_row, base_col) = self.origin(0);
                let count = usize::from((self.rng.next() & 0x3f) + 0x20);
                let threshold = (self.rng.next() & 0x7fff) + 0x8000;
                for &(dr, dc) in &self.bank[..count] {
                    let (row, col) = (base_row + dr, base_col + dc);
                    if !self.interior(row, col) {
                        continue;
                    }
                    let i = (row * self.side + col) as usize;
                    if matches!(self.terrain[i] & 0xf0, 0x20 | 0x80)
                        && self.result.resources[i] == 0
                        && self.rng.next() < threshold
                    {
                        self.result.resources[i] = family + (self.rng.next() % 15) as u8 + 1;
                        self.result.counts.mineral_cells[family_index] += 1;
                    }
                }
            }
        }
    }

    fn place_fish(&mut self) {
        let side = self.side as usize;
        // The PRNG visits columns first, including the first row and column.
        for col in 0..side - 1 {
            for row in 0..side - 1 {
                let i = row * side + col;
                if self.terrain[i] & 0xf0 == 0 && self.rng.next() > 0x9c40 {
                    let stock = (self.rng.next() & 0x0f) as u8;
                    self.result.resources[i] = stock;
                    self.result.counts.fish_writes += 1;
                    self.result.counts.fish_cells += usize::from(stock != 0);
                }
            }
        }
    }
}

fn prepare(
    side: usize,
    terrain: &[u8],
    rng_state: [u16; 3],
    mirror: MirrorMode,
) -> ContentPass<'_> {
    let [a, b, c] = rng_state;
    ContentPass {
        side: side as i32,
        mirror,
        terrain,
        bank: pattern_bank(),
        rng: NativeRng16 { a, b, c },
        protected: Vec::new(),
        live_collision: None,
        result: NativeContent {
            objects: vec![0; terrain.len()],
            flags: vec![0; terrain.len()],
            resources: vec![0; terrain.len()],
            counts: ContentCounts::default(),
            custom_stones: false,
            bonus_stone_access: Vec::new(),
            rng_state,
        },
    }
}

fn finish(mut pass: ContentPass<'_>) -> NativeContent {
    pass.result.rng_state = [pass.rng.a, pass.rng.b, pass.rng.c];
    pass.result
}

pub(super) fn place(
    side: usize,
    terrain: &[u8],
    rng_state: [u16; 3],
    mirror: MirrorMode,
    custom: Option<LegacyObjectOverrides>,
) -> NativeContent {
    let area = (side / 64).pow(2);
    let mut pass = prepare(side, terrain, rng_state, mirror);
    pass.place_objects(area, custom);
    pass.place_minerals(area);
    pass.place_fish();
    finish(pass)
}

pub(super) fn place_with_departures<T, E>(
    side: usize,
    terrain: &[u8],
    rng_state: [u16; 3],
    mirror: MirrorMode,
    custom: Option<LegacyObjectOverrides>,
    reserve: impl FnOnce(&[u8]) -> Result<(Vec<bool>, T), E>,
) -> Result<(NativeContent, T), E> {
    let area = (side / 64).pow(2);
    let mut pass = prepare(side, terrain, rng_state, mirror);
    pass.place_minerals(area);
    pass.place_fish();
    let (protected, selection) = reserve(&pass.result.resources)?;
    pass.protected = protected;
    pass.place_objects(area, custom);
    Ok((finish(pass), selection))
}

pub(super) fn place_island_objects(
    side: usize,
    terrain: &[u8],
    rng_state: [u16; 3],
    protected: Vec<bool>,
    resources: Vec<u8>,
    custom: Option<LegacyObjectOverrides>,
    bonus: &StartObjectLayer,
) -> NativeContent {
    let area = (side / 64).pow(2);
    let mut pass = prepare(side, terrain, rng_state, MirrorMode::None);
    pass.protected = protected;
    pass.live_collision = Some(vec![false; terrain.len()]);
    for &(cell, id) in &bonus.objects {
        let stone = (115..=126).contains(&id);
        pass.put_object(cell, id, if stone { 2 } else { 1 });
        if stone {
            let center = ((cell % side) as i32, (cell / side) as i32);
            for (_, i) in super::island_bonuses::disc(side, center, 3) {
                pass.live_collision.as_mut().unwrap()[i] = true;
            }
        }
    }
    pass.result
        .bonus_stone_access
        .clone_from(&bonus.stone_access);
    for &stock in &resources {
        match stock >> 4 {
            0 if stock != 0 => pass.result.counts.fish_cells += 1,
            family @ 1..=5 => pass.result.counts.mineral_cells[usize::from(family - 1)] += 1,
            _ => {}
        }
    }
    pass.result.counts.fish_writes = pass.result.counts.fish_cells;
    pass.result.resources = resources;
    pass.place_objects(area, custom);
    finish(pass)
}
