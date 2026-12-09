//! Native start selection on a fresh Area.
//! Town effects are simulated on a copy for later slots.

use std::{error::Error, fmt};

use super::{content::pattern_bank, MirrorMode, NativeRng16};

type Point = (i32, i32);
const MAX_SLOTS: usize = 20;
const MAX_ATTEMPTS: u32 = 1_000_000;
const LEVEL_BASE: [Point; 14] = [
    (-1, -2),
    (0, -2),
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (0, 0),
    (1, 0),
    (2, 0),
    (0, 1),
    (1, 1),
    (2, 1),
    (1, 2),
    (2, 2),
];
const LEVEL_END: [&[Point]; 4] = [
    &[(2, 3), (3, 2)],
    &[(2, 3), (3, 2)],
    &[(2, 3), (0, 2)],
    &[(3, 2)],
];
const OUTER: [[Point; 17]; 4] = [
    [
        (-2, -3),
        (-1, -3),
        (0, -3),
        (1, -2),
        (2, -1),
        (3, 0),
        (3, 1),
        (3, 3),
        (3, 4),
        (2, 4),
        (1, 3),
        (0, 2),
        (-1, 1),
        (-2, 0),
        (-2, -1),
        (4, 2),
        (-2, -2),
    ],
    [
        (-2, -3),
        (-1, -3),
        (0, -3),
        (1, -2),
        (2, -1),
        (3, 0),
        (3, 1),
        (3, 3),
        (3, 4),
        (2, 4),
        (1, 3),
        (0, 2),
        (-1, 1),
        (-2, 0),
        (-2, -1),
        (-2, -2),
        (4, 2),
    ],
    [
        (-2, -3),
        (-1, -3),
        (0, -3),
        (1, -2),
        (2, -1),
        (3, 0),
        (3, 1),
        (3, 3),
        (3, 4),
        (2, 4),
        (1, 3),
        (3, 2),
        (-1, 1),
        (-2, 0),
        (-2, -1),
        (-2, -2),
        (-1, 2),
    ],
    [
        (-2, -3),
        (-1, -3),
        (0, -3),
        (-2, -2),
        (1, -2),
        (-2, -1),
        (2, -1),
        (-2, 0),
        (3, 0),
        (-1, 1),
        (3, 1),
        (0, 2),
        (4, 2),
        (1, 3),
        (2, 3),
        (3, 3),
        (4, 3),
    ],
];
const LEVEL_NEIGHBOURS: [(i32, i32, i32, i32); 4] =
    [(-1, -1, 5, 7), (0, -1, 5, 7), (1, 1, 7, 5), (0, 1, 7, 5)];

// Unit counts and group origins, in creation order for each stock level.
type Group = (usize, i32, i32);
const GOODS_GROUPS: [&[Group]; 3] = [
    &[
        (1, -8, -16),
        (2, -8, -16),
        (16, -8, -16),
        (6, 8, 16),
        (1, 14, 10),
        (1, -4, 10),
    ],
    &[
        (2, -8, -16),
        (4, -8, -16),
        (32, -8, -16),
        (10, 8, 16),
        (2, 14, 10),
        (2, -4, 10),
        (4, 3, 6),
    ],
    &[
        (3, -8, -16),
        (6, -8, -16),
        (50, -8, -16),
        (12, 8, 16),
        (4, 14, 10),
        (4, -4, 10),
        (6, 3, 6),
    ],
];

#[derive(Clone, Copy)]
pub struct ClassicSlot {
    /// 0..3 select a nation; 255 requires all four profiles to fit.
    pub nation: u8,
    /// 1 is standard, 2 adds the native reinforcement group.
    pub kind: u8,
}

#[derive(Debug)]
pub enum StartError {
    Area,
    Slots,
    Goods,
    UnitPlacement { slot: usize },
    FinalClearance { slot: usize },
}

impl fmt::Display for StartError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Area => write!(out, "Départs Classique sur carte neuve de taille 64 à 768"),
            Self::Slots => write!(
                out,
                "Définir 1 à 20 joueurs avec une civilisation et un type de slot valides"
            ),
            Self::Goods => write!(out, "Niveau de biens Classique attendu entre 1 et 3"),
            Self::FinalClearance { slot } => write!(
                out,
                "Départ invalide sur le terrain final pour le joueur {}",
                slot + 1
            ),
            Self::UnitPlacement { slot } => write!(
                out,
                "Création des unités natives impossible pour le joueur {}",
                slot + 1
            ),
        }
    }
}

impl Error for StartError {}

#[derive(Clone)]
pub struct StartArea {
    pub(super) side: usize,
    pub(super) height: Vec<u8>,
    pub(super) terrain: Vec<u8>,
    pub(super) objects: Vec<u8>,
    pub(super) claim: Vec<u8>,
    pub(super) access: Vec<u8>,
    pub(super) resources: Vec<u8>,
}

impl StartArea {
    pub fn from_interleaved(side: usize, bytes: &[u8]) -> Result<Self, StartError> {
        if !(64..=768).contains(&side) || bytes.len() != side * side * 6 {
            return Err(StartError::Area);
        }
        let field = |channel| bytes.chunks_exact(6).map(|cell| cell[channel]).collect();
        Ok(Self {
            side,
            height: field(0),
            terrain: field(1),
            objects: field(2),
            claim: field(3),
            access: field(4),
            resources: field(5),
        })
    }

    pub(super) fn generated(
        side: usize,
        height: &[u8],
        terrain: &[u8],
        objects: &[u8],
        resources: &[u8],
    ) -> Self {
        let access = terrain
            .iter()
            .zip(objects)
            .map(|(&ground, &object)| {
                u8::from(
                    ground < 8
                        || ground == 0x70
                        || (object != 127 && (matches!(ground, 0x80 | 0x81) || object != 0)),
                )
            })
            .collect();
        let height = terrain
            .iter()
            .zip(height)
            .map(|(&ground, &level)| if ground < 8 { 0 } else { level })
            .collect();
        Self {
            side,
            height,
            terrain: terrain.to_vec(),
            objects: objects.to_vec(),
            claim: vec![255; terrain.len()],
            access,
            resources: resources.to_vec(),
        }
    }

    pub fn terrain(&self) -> &[u8] {
        &self.terrain
    }

    pub fn height(&self) -> &[u8] {
        &self.height
    }
    pub fn objects(&self) -> &[u8] {
        &self.objects
    }
    pub fn resources(&self) -> &[u8] {
        &self.resources
    }

    pub fn claims(&self) -> &[u8] {
        &self.claim
    }
    pub fn access(&self) -> &[u8] {
        &self.access
    }

    pub(super) fn index(&self, x: i32, y: i32) -> Option<usize> {
        let side = self.side as i32;
        ((0..side).contains(&x) && (0..side).contains(&y)).then(|| (y * side + x) as usize)
    }

    fn offset(&self, centre: usize, (dx, dy): Point) -> usize {
        centre
            .checked_add_signed((dy * self.side as i32 + dx) as isize)
            .expect("town footprint is inside the candidate margin")
    }
}

pub struct StartSelection {
    /// In requested player order. Exhausted slots keep their position as None.
    pub positions: Vec<Option<(u32, u32)>>,
    pub rng_state: [u16; 3],
    /// Internal town simulation for diagnostics. Keep the pre-town Area for export.
    pub simulated: StartArea,
}

pub(super) struct Footprint {
    level: Vec<Point>,
    occupied: Vec<Point>,
    slopes: Vec<(Point, i32, i32)>,
}

impl Footprint {
    pub(super) fn new(nation: usize) -> Self {
        let level: Vec<_> = LEVEL_BASE
            .into_iter()
            .chain(LEVEL_END[nation].iter().copied())
            .collect();
        let occupied = level.iter().copied().chain(OUTER[nation]).collect();
        let mut slopes = Vec::new();
        for &(x, y) in &level {
            for (dx, dy, low, high) in LEVEL_NEIGHBOURS {
                let neighbour = (x + dx, y + dy);
                if !level.contains(&neighbour) {
                    slopes.push((neighbour, low, high));
                }
            }
        }
        Self {
            level,
            occupied,
            slopes,
        }
    }

    fn target(&self, area: &StartArea, centre: usize) -> i32 {
        let sum: i32 = self
            .level
            .iter()
            .map(|&p| i32::from(area.height[area.offset(centre, p)]))
            .sum();
        let count = self.level.len() as i32;
        (sum + count / 2) / count
    }

    pub(super) fn fits(&self, area: &StartArea, centre: usize, nation: usize) -> bool {
        if self.occupied.iter().any(|&p| {
            let i = area.offset(centre, p);
            let family = area.terrain[i] & 0xf0;
            let allowed = family == 0x10
                || (nation == 1 && family == 0x40)
                || (nation == 2 && family == 0x90);
            !allowed || area.claim[i] != 255 || area.access[i] & 13 != 0
        }) {
            return false;
        }
        self.level_ok(area, centre)
    }

    pub(super) fn level_ok(&self, area: &StartArea, centre: usize) -> bool {
        let target = self.target(area, centre);
        self.slopes.iter().all(|&(p, low, high)| {
            let height = i32::from(area.height[area.offset(centre, p)]);
            height + low >= target && height - high <= target
        })
    }
}

/// Combines consecutive offsets on each row without filling gaps in the bank.
fn spans(offsets: &[Point]) -> Vec<(i32, i32, i32)> {
    let mut sorted = offsets.to_vec();
    sorted.sort_unstable_by_key(|&(dx, dy)| (dy, dx));
    let mut spans: Vec<(i32, i32, i32)> = Vec::new();
    for (dx, dy) in sorted {
        if let Some((row, _, end)) = spans.last_mut() {
            if *row == dy && *end == dx {
                *end += 1;
                continue;
            }
        }
        spans.push((dy, dx, dx + 1));
    }
    spans
}

struct RowSums {
    side: i32,
    sums: Vec<u32>,
}

impl RowSums {
    fn new(side: usize, mut value: impl FnMut(usize) -> u32) -> Self {
        let mut sums = vec![0; side * (side + 1)];
        for y in 0..side {
            let base = y * (side + 1);
            for x in 0..side {
                sums[base + x + 1] = sums[base + x] + value(y * side + x);
            }
        }
        Self {
            side: side as i32,
            sums,
        }
    }

    fn count(&self, x: i32, y: i32, spans: &[(i32, i32, i32)]) -> u32 {
        let mut count = 0;
        for &(dy, lo, hi) in spans {
            let y = y + dy;
            if (0..self.side).contains(&y) {
                let row = (y * (self.side + 1)) as usize;
                let start = (x + lo).clamp(0, self.side) as usize;
                let end = (x + hi).clamp(0, self.side) as usize;
                count += self.sums[row + end] - self.sums[row + start];
            }
        }
        count
    }
}

struct Quality {
    near: Vec<(i32, i32, i32)>,
    wide: Vec<(i32, i32, i32)>,
    grass: RowSums,
    unclaimed: RowSums,
    trees: RowSums,
    stones: RowSums,
    minerals: [RowSums; 5],
}

impl Quality {
    fn new(area: &StartArea) -> Self {
        let bank = pattern_bank();
        let side = area.side;
        let [unclaimed, trees, stones] = Self::live_fields(area);
        Self {
            near: spans(&bank[..3000]),
            wide: spans(&bank[..9995]),
            grass: RowSums::new(side, |i| u32::from(area.terrain[i] & 0xf0 == 0x10)),
            unclaimed,
            trees,
            stones,
            minerals: [0x10, 0x20, 0x30, 0x50, 0x40]
                .map(|kind| RowSums::new(side, |i| u32::from(area.resources[i] & 0xf0 == kind))),
        }
    }

    fn live_fields(area: &StartArea) -> [RowSums; 3] {
        let side = area.side;
        [
            RowSums::new(side, |i| u32::from(area.claim[i] == 255)),
            RowSums::new(side, |i| u32::from((68..=83).contains(&area.objects[i]))),
            RowSums::new(side, |i| match area.objects[i] {
                stone @ 115..=126 => u32::from(127 - stone),
                _ => 0,
            }),
        ]
    }

    fn passes(&self, x: i32, y: i32, attempt: u32) -> bool {
        let (unclaimed, grass, trees, stones, minima) = match attempt {
            0..30000 => (2900, 2000, 20..=30, 50..=100, [40, 20, 10, 5, 5]),
            30000..60000 => (2500, 1500, 12..=u32::MAX, 30..=u32::MAX, [30, 15, 5, 0, 0]),
            60000..100000 => (1500, 1000, 5..=u32::MAX, 15..=u32::MAX, [20, 10, 0, 0, 0]),
            _ => return true,
        };
        let near = |field: &RowSums| field.count(x, y, &self.near);
        near(&self.unclaimed) >= unclaimed
            && near(&self.grass) >= grass
            && trees.contains(&near(&self.trees))
            && stones.contains(&near(&self.stones))
            && minima
                .into_iter()
                .zip(&self.minerals)
                .all(|(min, field)| min == 0 || field.count(x, y, &self.wide) >= min)
    }
}

struct Runtime {
    area: StartArea,
    actors: Vec<bool>,
    rng: NativeRng16,
    footprint: [Footprint; 4],
}

impl Runtime {
    fn valid(&self, nation: u8, centre: usize) -> bool {
        let fits =
            |(profile, footprint): (usize, &Footprint)| footprint.fits(&self.area, centre, profile);
        if nation == 255 {
            self.footprint.iter().enumerate().all(fits)
        } else {
            fits((usize::from(nation), &self.footprint[usize::from(nation)]))
        }
    }

    fn town(
        &mut self,
        slot: usize,
        nation: u8,
        x: i32,
        y: i32,
        groups: &[Group],
        reinforced: bool,
    ) -> Result<(), StartError> {
        let profile = if nation == 255 {
            0
        } else {
            usize::from(nation)
        };
        let footprint = &self.footprint[profile];
        let centre = self.area.index(x, y).expect("candidate is inside map");
        let target = footprint.target(&self.area, centre) as u8;
        for &p in &footprint.occupied {
            let i = self.area.offset(centre, p);
            self.area.access[i] |= 8;
        }
        for &p in &footprint.level {
            let i = self.area.offset(centre, p);
            self.area.height[i] = target;
            self.area.objects[i] = 0;
        }
        let anchor = self
            .area
            .offset(centre, *LEVEL_END[profile].last().unwrap());
        self.area.objects[anchor] = 255;

        // The building and tower consume two draws each.
        for _ in 0..4 {
            self.rng.next();
        }
        let side = self.area.side as i32;
        let bank = pattern_bank();
        for &(dx, dy) in &bank[..3500] {
            let (px, py) = (x + dx, y + dy);
            if (1..side - 1).contains(&px) && (1..side - 1).contains(&py) {
                let i = (py * side + px) as usize;
                if self.area.claim[i] == 255 {
                    self.area.claim[i] = slot as u8;
                }
            }
        }

        for (mut remaining, dx, dy) in groups
            .iter()
            .copied()
            .chain(reinforced.then_some((10, 8, 16)))
        {
            for &(bx, by) in bank {
                if let Some(i) = self.area.index(x + dx + bx, y + dy + by) {
                    if !self.actors[i]
                        && self.area.terrain[i] >= 16
                        && self.area.access[i] & 15 == 0
                        && self.area.claim[i] == slot as u8
                    {
                        self.actors[i] = true;
                        self.rng.next();
                        self.rng.next();
                        remaining -= 1;
                        if remaining == 0 {
                            break;
                        }
                    }
                }
            }
            if remaining != 0 {
                return Err(StartError::UnitPlacement { slot });
            }
        }
        Ok(())
    }
}

pub fn select_classic_starts(
    area: StartArea,
    seed: u32,
    slots: &[ClassicSlot],
    goods: u8,
) -> Result<StartSelection, StartError> {
    select_classic_starts_with_mirror(area, seed, slots, goods, MirrorMode::None)
}

// For in-bounds map coordinates the native unsigned formula reduces to
// the axial distance on the grid with diagonal neighbours (+1,+1).
fn distance((x, y): Point, (other_x, other_y): Point) -> i32 {
    let (dx, dy) = (x - other_x, y - other_y);
    dx.abs().max(dy.abs()).max((dx - dy).abs())
}

struct Partners {
    points: [Point; 3],
    slots: [Option<usize>; 3],
    mode: MirrorMode,
}

impl Partners {
    fn new(mode: MirrorMode, enabled: &[bool], placed: &[Option<(u32, u32)>]) -> Self {
        let classes = if mode == MirrorMode::Both { 4 } else { 2 };
        let find_slot = |class| {
            enabled
                .iter()
                .zip(placed)
                .enumerate()
                .find(|&(i, (&live, point))| live && point.is_none() && i % classes == class)
                .map(|(i, _)| i)
        };
        let mut slots = [None; 3];
        if mode != MirrorMode::None {
            slots[0] = find_slot(1);
            if slots[0].is_some() && mode == MirrorMode::Both {
                slots[1] = find_slot(2);
                if slots[1].is_some() {
                    slots[2] = find_slot(3);
                }
            }
        }
        Self {
            points: [(0, 0); 3],
            slots,
            mode,
        }
    }

    fn set_origin(&mut self, side: usize, x: i32, y: i32) -> bool {
        let edge = side as i32 - 1;
        let swap = (y, x);
        let anti = (edge - y, edge - x);
        self.points = [
            if self.mode == MirrorMode::Short {
                anti
            } else {
                swap
            },
            anti,
            (edge - x, edge - y),
        ];
        (!self.mode.long() || distance((x, y), swap) > 60)
            && (!self.mode.short() || distance((x, y), anti) > 60)
    }

    fn iter(&self) -> impl Iterator<Item = (usize, Point)> + '_ {
        self.slots
            .iter()
            .zip(self.points)
            .filter_map(|(&slot, point)| slot.map(|i| (i, point)))
    }
}

pub fn select_classic_starts_with_mirror(
    area: StartArea,
    seed: u32,
    slots: &[ClassicSlot],
    goods: u8,
    mirror: MirrorMode,
) -> Result<StartSelection, StartError> {
    if area.claim.iter().any(|&owner| owner != 255) {
        return Err(StartError::Area);
    }
    if slots.is_empty()
        || slots.len() > MAX_SLOTS
        || slots
            .iter()
            .any(|s| !matches!(s.nation, 0..=3 | 255) || !matches!(s.kind, 1 | 2))
    {
        return Err(StartError::Slots);
    }
    let groups = goods
        .checked_sub(1)
        .and_then(|i| GOODS_GROUPS.get(usize::from(i)))
        .ok_or(StartError::Goods)?;
    let mut quality = Quality::new(&area);
    // Selection starts a new stream from the seed's low word.
    let mut runtime = Runtime {
        rng: NativeRng16::new(seed),
        footprint: std::array::from_fn(Footprint::new),
        actors: vec![false; area.claim.len()],
        area,
    };
    let mut positions = vec![None; slots.len()];
    let side = runtime.area.side;
    let margin = if matches!(mirror, MirrorMode::Long | MirrorMode::Short) {
        32
    } else {
        16
    };
    let span = side as u16 - (2 * margin - 1) as u16;
    let mut enabled = vec![true; slots.len()];
    let mut valid = vec![None; runtime.area.claim.len()];
    let mut scores = vec![None; runtime.area.claim.len()];
    for (i, &slot) in slots.iter().enumerate() {
        if positions[i].is_some() {
            continue;
        }
        let mut partners = Partners::new(mirror, &enabled, &positions);
        valid.fill(None);
        scores.fill(None);
        for attempt in 0..MAX_ATTEMPTS {
            let x = margin + i32::from(runtime.rng.scaled(span));
            let y = margin + i32::from(runtime.rng.scaled(span));
            if mirror != MirrorMode::None && !partners.set_origin(side, x, y) {
                continue;
            }
            let centre = runtime
                .area
                .index(x, y)
                .expect("candidate draw lies inside map");
            if !*valid[centre].get_or_insert_with(|| runtime.valid(slot.nation, centre)) {
                continue;
            }
            let tier = (attempt / 30000).min(2) as u8;
            if attempt < 100000 {
                if scores[centre].is_none_or(|(cached_tier, _)| tier != cached_tier) {
                    scores[centre] = Some((tier, quality.passes(x, y, attempt)));
                }
                if !scores[centre].is_some_and(|(_, passes)| passes) {
                    continue;
                }
            }
            if !partners.iter().all(|(partner, (px, py))| {
                runtime.area.index(px, py).is_some_and(|point| {
                    runtime.valid(slots[partner].nation, point) && quality.passes(px, py, attempt)
                })
            }) {
                continue;
            }
            // Native post-creation rechecks have no effect on the selection.
            // They only read validity, so they don't consume any draws.
            for (slot_id, (px, py)) in std::iter::once((i, (x, y))).chain(partners.iter()) {
                let player = slots[slot_id];
                runtime.town(slot_id, player.nation, px, py, groups, player.kind == 2)?;
                positions[slot_id] = Some((px as u32, py as u32));
            }
            if i + 1 < slots.len() {
                [quality.unclaimed, quality.trees, quality.stones] =
                    Quality::live_fields(&runtime.area);
            }
            break;
        }
        enabled[i] = positions[i].is_some();
    }
    Ok(StartSelection {
        positions,
        rng_state: [runtime.rng.a, runtime.rng.b, runtime.rng.c],
        simulated: runtime.area,
    })
}
