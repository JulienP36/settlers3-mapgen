//! Read-only statistics and spatial diagnostics for EDM/MAP Area data.

use crate::Map;
use std::collections::VecDeque;

pub const MINERALS: [&str; 5] = ["Charbon", "Fer", "Or", "Gemmes", "Soufre"];
pub const FAMILIES: [&str; 11] = [
    "Herbe",
    "Montagne",
    "Désert",
    "Marais",
    "Boue",
    "Rivage",
    "Rivière",
    "Eau",
    "Chemin runtime",
    "Agriculture runtime",
    "Autres",
];
pub const OBJECT_FAMILIES: [(&str, &[u8]); 13] = [
    (
        "Arbres adultes",
        &[68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81],
    ),
    ("Plantations", &[84]),
    ("Plantes et champignons", &[35, 36, 37, 38, 39, 40]),
    (
        "Fleurs et buissons",
        &[50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61],
    ),
    ("Souches", &[41, 42]),
    ("Roseaux", &[62, 63, 64, 65, 66, 67]),
    (
        "Pierres de construction",
        &[
            115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127,
        ],
    ),
    (
        "Pierres décoratives",
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
            25, 26, 27, 28,
        ],
    ),
    ("Récifs", &[111, 112, 113, 114]),
    ("Décor du désert", &[45, 46, 47, 48, 49]),
    ("Arbres morts", &[43, 44]),
    ("Tombes", &[34]),
    ("Épaves", &[29, 30, 31, 32, 33]),
];

pub fn terrain_family(id: u8) -> usize {
    match id {
        16 | 18 | 19 | 24 => 0,
        17 | 32..=35 | 128 | 129 => 1,
        20 | 64 | 65 => 2,
        21 | 80 | 81 => 3,
        23 | 144 | 145 => 4,
        48 => 5,
        96..=99 => 6,
        0..=7 => 7,
        28 => 8,
        22 => 9,
        _ => 10,
    }
}

pub fn snowy(id: u8) -> bool {
    matches!(id, 35 | 128 | 129)
}

#[derive(Default)]
pub struct Mineral {
    pub cells: usize,
    pub open_stock: usize,
    pub snow_stock: usize,
}

#[derive(Default)]
pub struct Stocks {
    pub trees: usize,
    pub stone: usize,
    pub fish: usize,
    pub ore: [usize; 5],
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LocalResource {
    Trees,
    Stones,
    Fish,
    Ore(usize),
}

impl LocalResource {
    pub fn units(self, cell: &[u8]) -> usize {
        let ground = cell[1];
        let object = cell[2];
        let stock = cell[5];
        match self {
            Self::Trees => usize::from(matches!(object, 68..=81 | 84 | 216..=222 | 224..=230)),
            Self::Stones if (115..127).contains(&object) => usize::from(127 - object),
            Self::Fish if ground <= 7 && (1..=15).contains(&stock) => usize::from(stock),
            Self::Ore(ore) if !snowy(ground) && ore_family(stock) == Some(ore) => {
                usize::from(stock & 15)
            }
            _ => 0,
        }
    }
}

impl Stocks {
    fn add(&mut self, cell: &[u8]) {
        self.trees += LocalResource::Trees.units(cell);
        self.stone += LocalResource::Stones.units(cell);
        self.fish += LocalResource::Fish.units(cell);
        if let Some(ore) = ore_family(cell[5]) {
            self.ore[ore] += LocalResource::Ore(ore).units(cell);
        }
    }
}

pub struct PlayerStats {
    pub slot: usize,
    pub position: (u32, u32),
    pub inner: Stocks,
    pub outer: Stocks,
    pub nearest: Option<(usize, usize)>,
}

/// The graph rank is zero-based, with ties ordered by first cell in file order.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ComponentSelection {
    Island(usize),
    Mountain(usize),
    Lake(usize),
    River(usize),
    Ocean,
    AllLakes,
}

#[derive(Default)]
struct SpatialLabels {
    land: Vec<u32>,
    mountains: Vec<u32>,
    water: Vec<u32>,
    rivers: Vec<u32>,
}

const OCEAN: u32 = u32::MAX;

pub struct MapStats {
    pub terrain: [usize; 256],
    pub objects: [usize; 256],
    pub heights: [usize; 256],
    pub families: [usize; FAMILIES.len()],
    pub minerals: [Mineral; 5],
    pub fish_cells: usize,
    pub fish_stock: usize,
    pub ocean: usize,
    pub islands: Vec<usize>,
    pub mountains: Vec<usize>,
    pub lakes: Vec<usize>,
    pub rivers: Vec<usize>,
    pub players: Vec<PlayerStats>,
    spatial: SpatialLabels,
    pub checks: Vec<(&'static str, usize)>,
}

impl MapStats {
    pub fn from_map(map: &Map, slots: impl IntoIterator<Item = (usize, (u32, u32))>) -> Self {
        let side = map.side();
        let size = side * side;
        let mut stats = Self {
            terrain: [0; 256],
            objects: [0; 256],
            heights: [0; 256],
            families: [0; FAMILIES.len()],
            minerals: Default::default(),
            fish_cells: 0,
            fish_stock: 0,
            ocean: 0,
            islands: Vec::new(),
            mountains: Vec::new(),
            lakes: Vec::new(),
            rivers: Vec::new(),
            players: Vec::new(),
            spatial: SpatialLabels::default(),
            checks: Vec::new(),
        };
        let mut wet_height = 0;
        let mut wrong_resource = 0;
        let mut wrong_object = 0;
        for cell in map.area().chunks_exact(6) {
            let [height, ground, object, _, _, stock] = <[u8; 6]>::try_from(cell).unwrap();
            let group = terrain_family(ground);
            stats.terrain[usize::from(ground)] += 1;
            stats.objects[usize::from(object)] += 1;
            stats.families[group] += 1;
            if ground > 7 {
                stats.heights[usize::from(height)] += 1;
            }
            if let Some(i) = ore_family(stock) {
                let mineral = &mut stats.minerals[i];
                mineral.cells += 1;
                if snowy(ground) {
                    mineral.snow_stock += usize::from(stock & 15);
                } else {
                    mineral.open_stock += usize::from(stock & 15);
                }
                wrong_resource += usize::from(group != 1 || stock & 15 == 0);
            } else if (1..=15).contains(&stock) && ground <= 7 {
                stats.fish_cells += 1;
                stats.fish_stock += usize::from(stock);
            } else {
                wrong_resource += usize::from(stock != 0);
            }
            wet_height += usize::from(ground <= 7 && height != 0);
            wrong_object += usize::from(match object {
                0 => false,
                111..=114 => ground > 7,
                _ => ground <= 7,
            });
        }
        let terrain = |i| map.area()[6 * i + 1];
        let land = components(side, size, |i| terrain(i) > 7, |_| false);
        stats.islands = land.parts.iter().map(|c| c.cells).collect();
        stats.spatial.land = land.ranked_labels(|_, rank| rank);

        let mountains = components(side, size, |i| terrain_family(terrain(i)) == 1, |_| false);
        stats.mountains = mountains.parts.iter().map(|c| c.cells).collect();
        stats.spatial.mountains = mountains.ranked_labels(|_, rank| rank);

        let rivers = components(
            side,
            size,
            |i| terrain_family(terrain(i)) == 6,
            |i| terrain(i) <= 7,
        );
        let orphan_rivers = rivers
            .parts
            .iter()
            .filter(|part| !part.touches_support)
            .count();
        stats.rivers = rivers.parts.iter().map(|c| c.cells).collect();
        stats.spatial.rivers = rivers.ranked_labels(|_, rank| rank);

        let water = components(side, size, |i| terrain(i) <= 7, |_| false);
        stats.spatial.water = water.ranked_labels(|component, _| {
            if component.edge {
                stats.ocean += component.cells;
                OCEAN
            } else {
                stats.lakes.push(component.cells);
                stats.lakes.len() as u32
            }
        });
        let mut invalid_starts = 0;
        let starts: Vec<_> = slots
            .into_iter()
            .filter(|&(_, (x, y))| {
                let valid = (x as usize) < side && (y as usize) < side;
                invalid_starts += usize::from(!valid);
                valid
            })
            .collect();
        for &(slot, position) in &starts {
            let (x, y) = (position.0 as i32, position.1 as i32);
            let mut inner = Stocks::default();
            let mut outer = Stocks::default();
            for row in (y - 100).max(0)..=(y + 100).min(side as i32 - 1) {
                for col in (x - 100).max(0)..=(x + 100).min(side as i32 - 1) {
                    let distance = hex_distance((x, y), (col, row));
                    if distance <= 50 {
                        inner.add(map.cell(col as usize, row as usize).unwrap());
                    } else if distance <= 100 {
                        outer.add(map.cell(col as usize, row as usize).unwrap());
                    }
                }
            }
            let nearest = starts
                .iter()
                .filter(|&&(other, _)| other != slot)
                .map(|&(other, (px, py))| {
                    let distance = hex_distance((x, y), (px as i32, py as i32))
                        .saturating_sub(70)
                        .max(0);
                    (distance as usize, other)
                })
                .min();
            stats.players.push(PlayerStats {
                slot,
                position,
                inner,
                outer,
                nearest,
            });
        }
        stats.checks = vec![
            ("Cases d’eau avec hauteur non nulle", wet_height),
            ("Ressources hors support ou inconnues", wrong_resource),
            ("Objets aquatiques ou terrestres hors support", wrong_object),
            (
                "Composantes fluviales sans contact avec l’eau",
                orphan_rivers,
            ),
            ("Départs hors carte", invalid_starts),
        ];
        stats
    }

    pub fn component_contains(&self, selection: ComponentSelection, index: usize) -> bool {
        let (labels, rank) = match selection {
            ComponentSelection::Island(rank) => (&self.spatial.land, rank),
            ComponentSelection::Mountain(rank) => (&self.spatial.mountains, rank),
            ComponentSelection::Lake(rank) => (&self.spatial.water, rank),
            ComponentSelection::River(rank) => (&self.spatial.rivers, rank),
            ComponentSelection::Ocean => return self.spatial.water.get(index) == Some(&OCEAN),
            ComponentSelection::AllLakes => {
                return self
                    .spatial
                    .water
                    .get(index)
                    .is_some_and(|&label| label != 0 && label != OCEAN);
            }
        };
        u32::try_from(rank)
            .ok()
            .and_then(|id| id.checked_add(1))
            .is_some_and(|id| id != OCEAN && labels.get(index) == Some(&id))
    }

    pub fn count_objects(&self, ids: &[u8]) -> usize {
        ids.iter().map(|&id| self.objects[usize::from(id)]).sum()
    }
}

pub fn ore_family(resource: u8) -> Option<usize> {
    let high = resource >> 4;
    (1..=5).contains(&high).then(|| usize::from(high - 1))
}

/// Maximum difference in height with an in-bounds hex neighbor.
pub fn local_slope(map: &Map, x: usize, y: usize) -> Option<u8> {
    let side = map.side();
    let height = map.cell(x, y)?[0];
    Some(
        neighbors(side, y * side + x)
            .map(|index| height.abs_diff(map.area()[index * 6]))
            .max()
            .unwrap_or(0),
    )
}

pub fn hex_distance((x, y): (i32, i32), (px, py): (i32, i32)) -> i32 {
    let (dx, dy) = (x - px, y - py);
    dx.abs().max(dy.abs()).max((dx - dy).abs())
}

struct Component {
    id: u32,
    cells: usize,
    edge: bool,
    touches_support: bool,
}

fn neighbors(side: usize, i: usize) -> impl Iterator<Item = usize> {
    let (x, y) = ((i % side) as i32, (i / side) as i32);
    [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1)]
        .into_iter()
        .filter_map(move |(dx, dy)| {
            let (x, y) = (x + dx, y + dy);
            ((0..side as i32).contains(&x) && (0..side as i32).contains(&y))
                .then(|| y as usize * side + x as usize)
        })
}

struct Components {
    parts: Vec<Component>,
    labels: Vec<u32>,
}

impl Components {
    fn ranked_labels(self, mut rank: impl FnMut(&Component, u32) -> u32) -> Vec<u32> {
        let mut ranks = vec![0; self.parts.len() + 1];
        for (i, part) in self.parts.iter().enumerate() {
            ranks[part.id as usize] = rank(part, (i + 1) as u32);
        }
        let mut labels = self.labels;
        for label in &mut labels {
            *label = ranks[*label as usize];
        }
        labels
    }
}

fn components(
    side: usize,
    size: usize,
    included: impl Fn(usize) -> bool,
    support: impl Fn(usize) -> bool,
) -> Components {
    let mut labels = vec![0; size];
    let mut queue = VecDeque::new();
    let mut parts = Vec::new();
    for i in 0..size {
        if labels[i] != 0 || !included(i) {
            continue;
        }
        let id = (parts.len() + 1) as u32;
        labels[i] = id;
        queue.push_back(i);
        let mut component = Component {
            id,
            cells: 0,
            edge: false,
            touches_support: false,
        };
        while let Some(cell) = queue.pop_front() {
            let (x, y) = (cell % side, cell / side);
            component.cells += 1;
            component.edge |= x == 0 || y == 0 || x + 1 == side || y + 1 == side;
            for j in neighbors(side, cell) {
                component.touches_support |= support(j);
                if labels[j] == 0 && included(j) {
                    labels[j] = id;
                    queue.push_back(j);
                }
            }
        }
        parts.push(component);
    }
    parts.sort_by_key(|part| std::cmp::Reverse(part.cells));
    Components { parts, labels }
}

/// Linear percentile of the non-water heights, as in the R4.
pub fn height_percentile(histogram: &[usize; 256], percentile: f64) -> f64 {
    let count = histogram.iter().sum::<usize>();
    if count == 0 {
        return 0.0;
    }
    let position = (count - 1) as f64 * percentile / 100.0;
    let at = |rank| {
        let mut total = 0;
        histogram
            .iter()
            .position(|&n| {
                total += n;
                total > rank
            })
            .unwrap_or(255) as f64
    };
    let lower = at(position.floor() as usize);
    lower + (at(position.ceil() as usize) - lower) * position.fract()
}

pub fn terrain_name(id: u8) -> &'static str {
    match id {
        0..=7 => "Eau",
        16 => "Herbe",
        17 | 33 => "Transition roche",
        18 | 19 => "Détail d’herbe",
        20 => "Transition herbe/désert",
        21 => "Transition herbe/marais",
        22 => "Agriculture runtime",
        23 | 144 | 145 => "Boue",
        24 => "Herbe sèche",
        28 => "Chemin runtime",
        32 => "Roche",
        34 => "Patch d’herbe rocheuse",
        35 => "Transition roche/neige",
        48 => "Rivage",
        64 => "Désert",
        65 => "Transition désert",
        80 => "Marais",
        81 => "Transition marais",
        96..=99 => "Rivière",
        112 => "Terrain sculpté",
        128 => "Neige",
        129 => "Transition neige",
        _ => "Terrain inconnu",
    }
}

pub fn object_name(id: u8) -> &'static str {
    match id {
        0 => "Aucun objet",
        68 | 69 => "Bouleau",
        70 | 71 => "Orme",
        72 => "Chêne",
        78 | 79 => "Palmier",
        85..=93 => "Blé",
        94..=102 => "Vigne",
        103..=110 => "Riz",
        115..=126 => "Pierre de construction",
        127 => "Pierre épuisée",
        208..=214 => "Souche d’arbre",
        216..=222 => "Pousse · stade 2",
        224..=230 => "Pousse · stade 1",
        247..=253 => "Nid d’abeilles",
        _ => OBJECT_FAMILIES
            .iter()
            .find(|(_, ids)| ids.contains(&id))
            .map_or("Objet inconnu", |&(name, _)| name),
    }
}
