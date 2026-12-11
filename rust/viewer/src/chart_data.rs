use eframe::egui::Color32;
use mapgen_edm::analysis::{
    height_percentile, ComponentSelection, LocalResource, MapStats, Stocks, MINERALS,
    OBJECT_FAMILIES,
};

use crate::{
    mining_view::{HeightBand, MapScope},
    PLAYER_COLORS,
};

pub const TITLES: [&str; 17] = [
    "Familles de terrain",
    "Stock minier",
    "Stock des pierres de construction",
    "Arbres et pousses",
    "Familles d’objets",
    "Distribution des hauteurs terrestres",
    "Agriculture",
    "Distance au joueur le plus proche",
    "Arbres proches",
    "Pierres proches",
    "Poissons proches",
    "Stock minier proche",
    "Taille des îles",
    "Taille des massifs",
    "Taille des lacs",
    "Taille des rivières",
    "Comparaison A/B",
];
pub const COMPARISON: usize = TITLES.len() - 1;

// Series palettes from the Python R4 chart renderer, including its endpoint gradients.
const ORES: [Rgb; 5] = [
    (55, 55, 55),
    (255, 148, 0),
    (235, 202, 35),
    (206, 0, 0),
    (196, 178, 92),
];
const GRASS: Rgb = (72, 148, 69);
const OCEAN: Rgb = (27, 98, 176);
const LAKES: Rgb = (63, 151, 226);
const OPEN_ROCK: &[u8] = &[17, 32, 33, 34];
const SNOW: &[u8] = &[35, 128, 129];
const WATER: &[u8] = &[0, 1, 2, 3, 4, 5, 6, 7];
const TREES: &[u8] = &[68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 80, 81];
const PALMS: &[u8] = &[78, 79];
const STAGE_2: &[u8] = &[216, 217, 218, 219, 220, 222, 221];
const STAGE_1: &[u8] = &[224, 225, 226, 227, 228, 230, 229];
const PLANTATIONS: &[u8] = &[84];
const PILES: &[u8] = OBJECT_FAMILIES[6].1;
const INNER: &str = "0–50 HEX";
const OUTER: &str = "51–100 HEX";

pub type Rgb = (u8, u8, u8);
pub fn color((r, g, b): Rgb) -> Color32 {
    Color32::from_rgb(r, g, b)
}
fn blend(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let c =
        |x: u8, y: u8| (f64::from(x) + (f64::from(y) - f64::from(x)) * t).round_ties_even() as u8;
    (c(a.0, b.0), c(a.1, b.1), c(a.2, b.2))
}
fn gradient(a: Rgb, b: Rgb, i: usize, n: usize) -> Rgb {
    blend(a, b, i as f64 / n.saturating_sub(1).max(1) as f64)
}
fn amount_color(value: usize, mid: usize, max: usize) -> Rgb {
    let (low, middle, high) = ((220, 60, 45), (235, 190, 55), (45, 170, 75));
    if max == 0 {
        low
    } else if value <= mid {
        blend(low, middle, value as f64 / mid.max(1) as f64)
    } else {
        blend(middle, high, (value - mid) as f64 / (max - mid) as f64)
    }
}
fn amount_colors(values: &[usize]) -> impl Iterator<Item = Rgb> + '_ {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let mid = sorted.get(sorted.len() / 2).copied().unwrap_or_default();
    let max = sorted.last().copied().unwrap_or_default();
    values
        .iter()
        .map(move |&value| amount_color(value, mid, max))
}
pub fn player_color(slot: usize) -> Color32 {
    color(PLAYER_COLORS[slot % PLAYER_COLORS.len()])
}

#[derive(Clone, Copy)]
pub enum Detail {
    Terrain(&'static [u8]),
    Object(&'static [u8]),
    ObjectId(u8),
    Mineral(usize),
    Fish,
}

pub struct Segment {
    pub value: f64,
    pub color: Color32,
    pub label: &'static str,
    pub scope: Option<MapScope>,
    pub details: Vec<Detail>,
}
impl Segment {
    fn new(value: usize, rgb: Rgb, label: &'static str, scope: Option<MapScope>) -> Self {
        Self {
            value: value as f64,
            color: color(rgb),
            label,
            scope,
            details: Vec::new(),
        }
    }
    fn detail(mut self, detail: Detail) -> Self {
        self.details.push(detail);
        self
    }
}
pub type Stack = Vec<Segment>;

pub struct Group {
    pub label: String,
    pub columns: Vec<Stack>,
    pub player: Option<usize>,
    pub nearest: Option<usize>,
    pub medal: Option<usize>,
}
impl Group {
    fn single(label: impl Into<String>, segments: Stack) -> Self {
        Self {
            label: label.into(),
            columns: vec![segments],
            player: None,
            nearest: None,
            medal: None,
        }
    }
    fn player(slot: usize, segments: Stack) -> Self {
        let mut group = Self::single(format!("P{}", slot + 1), segments);
        group.player = Some(slot);
        group
    }
}
pub fn total(column: &[Segment]) -> f64 {
    column.iter().map(|s| s.value).sum()
}

pub struct Figure {
    pub groups: Vec<Group>,
    pub unit: &'static str,
    pub legend: Vec<(&'static str, Color32)>,
    pub note: &'static str,
    pub empty: &'static str,
}

fn terrain(s: &MapStats, label: &'static str, rgb: Rgb, ids: &'static [u8]) -> Segment {
    let count = ids.iter().map(|&id| s.terrain[id as usize]).sum();
    Segment::new(count, rgb, label, Some(MapScope::Terrain(ids))).detail(Detail::Terrain(ids))
}
fn mountains(s: &MapStats) -> Stack {
    vec![
        terrain(s, "Roche", (109, 109, 103), &[17, 32, 33]),
        terrain(s, "Patch d’herbe rocheuse", (178, 157, 52), &[34]),
        terrain(s, "Neige", (220, 222, 218), SNOW),
    ]
}
fn water(s: &MapStats) -> Stack {
    [
        ("Mer", s.ocean, OCEAN, ComponentSelection::Ocean),
        (
            "Lacs",
            s.families[7].saturating_sub(s.ocean),
            LAKES,
            ComponentSelection::AllLakes,
        ),
    ]
    .into_iter()
    .map(|(name, count, rgb, part)| {
        Segment::new(count, rgb, name, Some(MapScope::Component(part)))
            .detail(Detail::Terrain(WATER))
    })
    .collect()
}
fn objects(s: &MapStats, label: &'static str, rgb: Rgb, ids: &'static [u8]) -> Segment {
    Segment::new(
        s.count_objects(ids),
        rgb,
        label,
        Some(MapScope::Objects(ids)),
    )
    .detail(Detail::Object(ids))
}

fn forestry(s: &MapStats) -> Stack {
    let mut stage2 = objects(s, "Pousses stade 2", (72, 155, 72), STAGE_2);
    stage2.details = vec![Detail::Object(&STAGE_2[..6]), Detail::Object(&STAGE_2[6..])];
    let mut stage1 = objects(s, "Pousses stade 1", (105, 185, 88), STAGE_1);
    stage1.details = vec![Detail::Object(&STAGE_1[..6]), Detail::Object(&STAGE_1[6..])];
    vec![
        objects(s, "Arbres adultes", (45, 125, 60), TREES),
        stage2,
        stage1,
        objects(s, "Plantations", (150, 210, 112), PLANTATIONS),
        objects(s, "Palmiers adultes", (155, 175, 65), PALMS),
    ]
}
fn agriculture(s: &MapStats) -> Stack {
    [
        (
            "Blé",
            (235, 205, 75),
            &[85, 86, 87, 88, 89, 90, 91, 92, 93][..],
        ),
        (
            "Vigne",
            (165, 85, 185),
            &[94, 95, 96, 97, 98, 99, 100, 101, 102],
        ),
        (
            "Riz",
            (80, 170, 85),
            &[103, 104, 105, 106, 107, 108, 109, 110],
        ),
        (
            "Nids d’abeilles",
            (205, 118, 24),
            &[247, 248, 249, 250, 251, 252, 253],
        ),
    ]
    .into_iter()
    .map(|(name, rgb, ids)| objects(s, name, rgb, ids))
    .collect()
}

type Subsets = &'static [(&'static str, &'static [u8])];
fn decoration(s: &MapStats) -> Vec<Group> {
    let families: [(&str, Rgb, Subsets); 13] = [
        (
            "Arbres adultes",
            (45, 125, 60),
            &[("Arbres adultes", TREES), ("Palmiers adultes", PALMS)],
        ),
        ("Petites pousses", (150, 210, 112), &[("", PLANTATIONS)]),
        (
            "Plantes et champignons",
            (92, 150, 78),
            &[
                ("Petites plantes", &[35, 36, 37]),
                ("Champignons", &[38, 39, 40]),
            ],
        ),
        (
            "Fleurs et buissons",
            (190, 92, 150),
            &[
                ("Petites fleurs", &[50, 51, 52]),
                ("Petits buissons", &[53, 54, 55, 56]),
                ("Buissons", &[57, 58, 59, 60, 61]),
            ],
        ),
        ("Souches", (122, 88, 50), &[("", OBJECT_FAMILIES[4].1)]),
        ("Roseaux", (88, 164, 92), &[("", OBJECT_FAMILIES[5].1)]),
        ("Pierres de construction", (185, 185, 170), &[("", PILES)]),
        (
            "Pierres décoratives",
            (135, 135, 135),
            &[
                ("Grosses pierres", &[1, 2, 3, 4, 5, 6, 7, 8]),
                ("Pierres décoratives", &[9, 10, 11, 12]),
                ("Pierres de bordure", &[13, 14, 15, 16, 17, 18, 19, 20]),
                ("Petites pierres", &[21, 22, 23, 24, 25, 26, 27, 28]),
            ],
        ),
        ("Récifs", (66, 60, 57), &[("", OBJECT_FAMILIES[8].1)]),
        (
            "Décors désertiques",
            (212, 157, 70),
            &[("Cactus", &[45, 46, 47, 48]), ("Squelettes", &[49])],
        ),
        ("Arbres morts", (86, 72, 58), &[("", OBJECT_FAMILIES[10].1)]),
        ("Tombes", (92, 92, 104), &[("", OBJECT_FAMILIES[11].1)]),
        ("Épaves", (112, 83, 58), &[("", OBJECT_FAMILIES[12].1)]),
    ];
    families
        .into_iter()
        .map(|(name, base, subsets)| {
            let stack = subsets
                .iter()
                .enumerate()
                .map(|(i, &(label, ids))| {
                    let weight =
                        0.10 + 0.35 * i as f64 / subsets.len().saturating_sub(1).max(1) as f64;
                    objects(s, label, blend(base, (255, 255, 255), weight), ids)
                })
                .collect();
            Group::single(name, stack)
        })
        .collect()
}
fn mineral_legend() -> Vec<(&'static str, Color32)> {
    MINERALS.into_iter().zip(ORES.map(color)).collect()
}
fn individual(stack: Stack) -> Vec<Group> {
    stack
        .into_iter()
        .map(|mut segment| {
            let label = segment.label;
            segment.label = "";
            Group::single(label, vec![segment])
        })
        .collect()
}

pub fn figure(index: usize, s: &MapStats) -> Figure {
    let mut legend = Vec::new();
    let mut note = "";
    let mut empty = "Aucune donnée pour cette carte.";
    let (groups, unit) = match index {
        0 => {
            let mut groups = vec![
                Group::single(
                    "Herbe",
                    vec![
                        terrain(s, "Herbe verte", GRASS, &[16]),
                        terrain(s, "Détails d’herbe", (101, 166, 78), &[18, 19]),
                        terrain(s, "Herbe sèche", (177, 157, 82), &[24]),
                    ],
                ),
                Group::single("Montagne", mountains(s)),
            ];
            for (name, rgb, ids) in [
                ("Désert", (211, 177, 80), &[20, 64, 65][..]),
                ("Marais", (25, 89, 79), &[21, 80, 81]),
                ("Boue", (147, 112, 72), &[23, 144, 145]),
                ("Rivage", (211, 192, 131), &[48]),
                ("Rivière", (38, 145, 196), &[96, 97, 98, 99]),
            ] {
                groups.push(Group::single(name, vec![terrain(s, "", rgb, ids)]));
            }
            groups.push(Group::single("Eau", water(s)));
            legend = groups
                .iter()
                .flat_map(|g| g.columns[0].iter())
                .filter(|s| !s.label.is_empty())
                .map(|s| (s.label, s.color))
                .collect();
            (groups, "cases")
        }
        1 => {
            legend = mineral_legend();
            note = "Teinte claire = sous neige";
            let groups = s
                .minerals
                .iter()
                .enumerate()
                .map(|(i, ore)| {
                    let rock = Segment::new(
                        ore.open_stock,
                        ORES[i],
                        "À ciel ouvert",
                        Some(MapScope::Mineral {
                            ore: i,
                            snow: false,
                        }),
                    )
                    .detail(Detail::Mineral(i))
                    .detail(Detail::Terrain(OPEN_ROCK));
                    let snow = Segment::new(
                        ore.snow_stock,
                        blend(ORES[i], (235, 235, 235), 0.58),
                        "Sous neige",
                        Some(MapScope::Mineral { ore: i, snow: true }),
                    )
                    .detail(Detail::Mineral(i))
                    .detail(Detail::Terrain(SNOW));
                    Group::single(MINERALS[i], vec![rock, snow])
                })
                .collect();
            (groups, "Unités de minerai")
        }
        2 => {
            let groups = (115u8..=127)
                .filter(|&id| s.objects[id as usize] > 0)
                .map(|id| {
                    let units = usize::from(127 - id);
                    // The number is formatted by the renderer using the current locale.
                    Group::single(
                        units.to_string(),
                        vec![Segment::new(
                            s.objects[id as usize],
                            amount_color(units, 6, 12),
                            "",
                            Some(MapScope::ObjectRange(id, id)),
                        )
                        .detail(Detail::ObjectId(id))],
                    )
                })
                .collect();
            (groups, "piles")
        }
        3 => (individual(forestry(s)), "objets"),
        4 => {
            note = "Survole un segment pour voir la sous-famille et les IDs.";
            (decoration(s), "objets")
        }
        5 => {
            let groups = [
                ("P10 bas", 10.0),
                ("P25 bas", 25.0),
                ("Médiane", 50.0),
                ("P75 haut", 75.0),
                ("P90 haut", 90.0),
                ("P95 haut", 95.0),
                ("P99 haut", 99.0),
                ("Maximum", 100.0),
            ]
            .into_iter()
            .enumerate()
            .map(|(i, (name, p))| {
                let value = height_percentile(&s.heights, p);
                let band = match i {
                    0..=2 => HeightBand::AtMost(value.floor() as u8),
                    7 => HeightBand::Equal(value as u8),
                    _ => HeightBand::AtLeast(value.ceil() as u8),
                };
                let segment = Segment {
                    value,
                    color: color(gradient((226, 236, 220), (92, 88, 79), i, 8)),
                    label: "",
                    scope: Some(MapScope::Height(band)),
                    details: Vec::new(),
                };
                Group::single(name, vec![segment])
            })
            .collect();
            (groups, "hauteur")
        }
        6 => {
            empty = "Aucune culture sur la carte affichée";
            let stack = agriculture(s);
            legend = stack.iter().map(|s| (s.label, s.color)).collect();
            (individual(stack), "cases")
        }
        7 => {
            let values: Vec<_> = s
                .players
                .iter()
                .map(|p| p.nearest.map_or(0, |(d, _)| d))
                .collect();
            let groups = s
                .players
                .iter()
                .zip(&values)
                .zip(amount_colors(&values))
                .map(|((p, &distance), rgb)| {
                    let nearest = p.nearest.map(|(_, slot)| slot);
                    let scope = nearest
                        .and_then(|slot| s.players.iter().find(|p| p.slot == slot))
                        .map(|other| MapScope::Starts(p.position, other.position));
                    let mut group =
                        Group::player(p.slot, vec![Segment::new(distance, rgb, "", scope)]);
                    group.nearest = nearest;
                    group
                })
                .collect();
            (groups, "HEX")
        }
        8..=10 => {
            let (measure, resource, unit): (fn(&Stocks) -> usize, LocalResource, _) = match index {
                8 => (|m| m.trees, LocalResource::Trees, "arbres"),
                9 => (|m| m.stone, LocalResource::Stones, "Unités de stock"),
                _ => (|m| m.fish, LocalResource::Fish, "Unités de stock"),
            };
            note = "Foncé : 0–50 HEX · clair : 51–100 HEX";
            let values: Vec<_> = s
                .players
                .iter()
                .map(|p| measure(&p.inner) + measure(&p.outer))
                .collect();
            let groups = s
                .players
                .iter()
                .zip(amount_colors(&values))
                .map(|(p, rgb)| {
                    let segments = [
                        (true, INNER, measure(&p.inner), rgb),
                        (
                            false,
                            OUTER,
                            measure(&p.outer),
                            blend(rgb, (245, 245, 245), 0.34),
                        ),
                    ]
                    .into_iter()
                    .map(|(inner, name, count, rgb)| {
                        Segment::new(
                            count,
                            rgb,
                            name,
                            Some(MapScope::Nearby {
                                position: p.position,
                                inner,
                                resource,
                            }),
                        )
                    })
                    .collect();
                    Group::player(p.slot, segments)
                })
                .collect();
            (groups, unit)
        }
        11 => {
            legend = mineral_legend();
            note = "Barre gauche : 0–50 HEX · droite : 51–100 HEX";
            let groups = s
                .players
                .iter()
                .map(|p| {
                    let stack = |inner, ores: [usize; 5]| {
                        ores.into_iter()
                            .enumerate()
                            .map(|(i, value)| {
                                Segment::new(
                                    value,
                                    ORES[i],
                                    MINERALS[i],
                                    Some(MapScope::Nearby {
                                        position: p.position,
                                        inner,
                                        resource: LocalResource::Ore(i),
                                    }),
                                )
                                .detail(Detail::Mineral(i))
                            })
                            .collect()
                    };
                    let mut group = Group::player(p.slot, stack(true, p.inner.ore));
                    group.columns.push(stack(false, p.outer.ore));
                    group
                })
                .collect();
            (groups, "Unités de stock")
        }
        12..=15 => {
            type Component = fn(usize) -> ComponentSelection;
            let (sizes, scope, first, last): (_, Component, _, _) = match index {
                12 => (
                    &s.islands,
                    ComponentSelection::Island,
                    (40, 110, 45),
                    (135, 205, 90),
                ),
                13 => (
                    &s.mountains,
                    ComponentSelection::Mountain,
                    (75, 75, 72),
                    (175, 175, 170),
                ),
                14 => (
                    &s.lakes,
                    ComponentSelection::Lake,
                    (20, 85, 160),
                    (125, 205, 245),
                ),
                _ => (
                    &s.rivers,
                    ComponentSelection::River,
                    (20, 105, 175),
                    (115, 210, 235),
                ),
            };
            if sizes.len() > 20 {
                note = "20 plus grandes composantes";
            }
            let groups = sizes
                .iter()
                .take(20)
                .enumerate()
                .map(|(i, &size)| {
                    let mut group = Group::single(
                        format!("#{}", i + 1),
                        vec![Segment::new(
                            size,
                            gradient(first, last, i, sizes.len().min(20)),
                            "",
                            Some(MapScope::Component(scope(i))),
                        )],
                    );
                    group.medal = (i < 3).then_some(i);
                    group
                })
                .collect();
            (groups, "cases")
        }
        _ => unreachable!("comparison uses its own layout"),
    };
    Figure {
        groups,
        unit,
        legend,
        note,
        empty,
    }
}

fn comparison_metrics(s: &MapStats) -> [Stack; 8] {
    let land = s
        .families
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != 7)
        .map(|(_, n)| *n)
        .sum();
    let stone = (115..127).map(|id| (127 - id) * s.objects[id]).sum();
    let ores = s
        .minerals
        .iter()
        .enumerate()
        .map(|(i, m)| {
            Segment::new(m.open_stock + m.snow_stock, ORES[i], MINERALS[i], None)
                .detail(Detail::Mineral(i))
        })
        .collect();
    [
        vec![Segment::new(land, GRASS, "Cases terrestres", None)],
        water(s),
        mountains(s),
        forestry(s),
        vec![Segment::new(stone, (125, 125, 120), "Pierre", None).detail(Detail::Object(PILES))],
        ores,
        vec![Segment::new(s.fish_stock, (53, 138, 215), "Poisson", None).detail(Detail::Fish)],
        agriculture(s),
    ]
}

pub fn comparison<'a>(maps: impl IntoIterator<Item = &'a MapStats>) -> Figure {
    let mut groups: Vec<_> = [
        "Terre",
        "Eau",
        "Montagne",
        "Arbres et pousses",
        "Stock pierre",
        "Stock minier",
        "Stock poisson",
        "Agriculture",
    ]
    .into_iter()
    .map(|name| Group {
        label: name.into(),
        columns: Vec::new(),
        player: None,
        nearest: None,
        medal: None,
    })
    .collect();
    for map in maps {
        for (group, column) in groups.iter_mut().zip(comparison_metrics(map)) {
            group.columns.push(column);
        }
    }
    Figure {
        groups,
        unit: "",
        legend: mineral_legend(),
        note: "Même échelle pour toutes les cartes sur une ligne.",
        empty: "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mapgen_edm::Map;

    fn analyze(bytes: &[u8]) -> MapStats {
        let map = Map::from_bytes(bytes).unwrap();
        MapStats::from_map(&map, map.starts().iter().copied().enumerate())
    }

    #[test]
    fn chart_stacks_and_comparison_match_r4_reference_maps() {
        let a = analyze(crate::REFERENCE);
        let b = analyze(include_bytes!(
            "../../../tests/fixtures/imported_map_r50/Wokkel.map"
        ));

        let terrain = figure(0, &b);
        let mountain = &terrain.groups[1].columns[0];
        assert_eq!(
            mountain
                .iter()
                .map(|s| s.value as usize)
                .collect::<Vec<_>>(),
            [28_747, 0, 2_748]
        );
        assert!(matches!(mountain[1].scope, Some(MapScope::Terrain(&[34]))));
        let decorations = figure(4, &a);
        assert_eq!(
            decorations.groups[2].columns[0]
                .iter()
                .map(|s| s.value as usize)
                .collect::<Vec<_>>(),
            [346, 315]
        );
        let nearby = figure(11, &a);
        assert_eq!(
            (
                total(&nearby.groups[0].columns[0]),
                total(&nearby.groups[0].columns[1])
            ),
            (0.0, 33_930.0)
        );
        assert_eq!(nearby.groups.len(), 12);
        assert!(matches!(
            nearby.groups[0].columns[1][0].scope,
            Some(MapScope::Nearby { inner: false, .. })
        ));

        let ab = comparison([&a, &b]);
        let totals: Vec<_> = ab
            .groups
            .iter()
            .map(|row| {
                [
                    total(&row.columns[0]) as usize,
                    total(&row.columns[1]) as usize,
                ]
            })
            .collect();
        assert_eq!(
            totals,
            [
                [434_915, 123_223],
                [154_909, 286_377],
                [68_961, 31_495],
                [1658, 2936],
                [17_759, 5376],
                [828_780, 95_936],
                [392_892, 270_464],
                [0, 0],
            ]
        );
        assert_eq!(figure(1, &a).legend[0], ("Charbon", Color32::from_gray(55)));
    }
}
