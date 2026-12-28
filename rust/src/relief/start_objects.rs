use super::{
    island_bonuses::{components, disc, ordered_centres},
    player_starts::{hex_distance, index, Point},
    python_random::PythonRandom,
    seed_stream::SeedStream,
    upgraded_objects::{adult_tree_draw, custom_stone_quantities, STONE_FOOTPRINT},
    IslandCheck, StartSwampProfile,
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct StartObjectsProfile {
    pub forest_enabled: bool,
    pub adults: u8,
    pub saplings: u8,
    pub stones_enabled: bool,
    pub anchors: u8,
    pub average_quantity: f64,
}

impl Default for StartObjectsProfile {
    fn default() -> Self {
        Self {
            forest_enabled: false,
            adults: 30,
            saplings: 20,
            stones_enabled: false,
            anchors: 15,
            average_quantity: 10.0,
        }
    }
}

impl StartObjectsProfile {
    pub fn is_valid(self) -> bool {
        (1..=100).contains(&self.adults)
            && (1..=100).contains(&self.saplings)
            && (1..=50).contains(&self.anchors)
            && (1.0..=12.0).contains(&self.average_quantity)
    }
}

#[derive(Default)]
pub(super) struct StartObjectLayer {
    pub(super) objects: Vec<(usize, u8)>,
    pub(super) stone_access: Vec<usize>,
    pub(super) checks: Vec<IslandCheck>,
}

fn min_radius(count: usize, spacing: i32) -> i32 {
    for radius in 0.. {
        let middle = (radius, radius);
        let mut chosen = Vec::new();
        for (p, _) in disc((2 * radius + 1) as usize, middle, radius) {
            if chosen.iter().all(|&q| hex_distance(p, q) >= spacing) {
                chosen.push(p);
                if chosen.len() >= count {
                    return radius;
                }
            }
        }
    }
    unreachable!()
}

pub(super) fn plan(
    side: usize,
    terrain: &[u8],
    positions: &[Option<(u32, u32)>],
    reserved: &[bool],
    seed: u32,
    placement: StartSwampProfile,
    settings: StartObjectsProfile,
    grass_variants: bool,
) -> StartObjectLayer {
    if !settings.forest_enabled && !settings.stones_enabled {
        return StartObjectLayer::default();
    }
    let mut layer = StartObjectLayer::default();
    let mut occupied = reserved.to_vec();
    let mut tree_clearance = vec![false; terrain.len()];
    let mut stone_clearance = tree_clearance.clone();
    let mut labels = vec![0; terrain.len()];
    let mut label = 0;
    components(
        side,
        &terrain.iter().map(|&id| id > 7).collect::<Vec<_>>(),
        |cells| {
            label += 1;
            for &i in cells.iter() {
                labels[i] = label;
            }
        },
    );
    let starts: Vec<_> = positions
        .iter()
        .flatten()
        .map(|&(x, y)| (x as i32, y as i32))
        .collect();
    for &p in &starts {
        // The entire object footprint must stay outside the technical start area.
        for (_, i) in disc(side, p, 14) {
            occupied[i] = true;
        }
    }
    let mut rng = SeedStream::from_seed(seed);
    let mut search_rng = PythonRandom::new(seed, "rust_start_object_centres");
    let draw_adult = adult_tree_draw();
    let adult_target = usize::from(settings.adults);
    let tree_target = adult_target + usize::from(settings.saplings);
    let stone_target = usize::from(settings.anchors);
    let mut forest_ok = starts.len() == positions.len();
    let mut stones_ok = forest_ok;
    for stone in [false, true] {
        let (target, spacing, footprint): (_, _, &[(i32, i32)]) = if stone {
            if !settings.stones_enabled {
                continue;
            }
            (stone_target, 4, &STONE_FOOTPRINT)
        } else {
            if !settings.forest_enabled {
                continue;
            }
            (tree_target, 3, &[(0, 0)])
        };
        let radius = min_radius(target, spacing) + if stone { 2 } else { 0 };
        for &start in &starts {
            let mass = labels[start.1 as usize * side + start.0 as usize];
            let legal = |i: usize| {
                let (x, y) = (i % side, i / side);
                x > 0
                    && y > 0
                    && x + 1 < side
                    && y + 1 < side
                    && labels[i] == mass
                    && !occupied[i]
                    && (terrain[i] == 16 || grass_variants && matches!(terrain[i], 18 | 19 | 24))
            };
            let centres = ordered_centres(side, start, placement, &mut search_rng, legal);
            let mut selected = Vec::new();
            let mut chosen_centre = None;
            let legal_anchor = |p: Point| {
                footprint
                    .iter()
                    .all(|&(dx, dy)| index(side, p.0 + dx, p.1 + dy).is_some_and(legal))
                    && index(side, p.0, p.1).is_some_and(|i| {
                        if stone {
                            !stone_clearance[i]
                        } else {
                            !tree_clearance[i]
                        }
                    })
            };
            let pack = |points: Vec<Point>| {
                let mut anchors = Vec::new();
                for point in points {
                    if anchors
                        .iter()
                        .all(|&other| hex_distance(point, other) >= spacing)
                    {
                        anchors.push(point);
                        if anchors.len() >= target {
                            break;
                        }
                    }
                }
                anchors
            };
            for centre in centres {
                let points = disc(side, centre, radius)
                    .map(|(p, _)| p)
                    .filter(|&p| legal_anchor(p))
                    .collect();
                let trial = pack(points);
                if chosen_centre.is_none() || trial.len() > selected.len() {
                    selected = trial;
                    chosen_centre = Some(centre);
                }
                if selected.len() == target {
                    break;
                }
            }
            if selected.len() < target {
                if let Some(centre) = chosen_centre {
                    // Grow around the best legal centre on this island. Empty
                    // parts of the search envelope are never reserved.
                    let mut points = disc(side, centre, 2 * side as i32)
                        .map(|(p, _)| p)
                        .filter(|&p| legal_anchor(p))
                        .collect::<Vec<_>>();
                    points.sort_by_key(|&p| hex_distance(centre, p));
                    let expanded = pack(points);
                    if expanded.len() > selected.len() {
                        selected = expanded;
                    }
                }
            }
            if stone {
                stones_ok &= selected.len() == target;
            } else {
                forest_ok &= selected.len() == target;
                if let Some(centre) = chosen_centre {
                    selected.sort_by_key(|&p| hex_distance(centre, p));
                }
            }
            let ids: Vec<_> = if stone {
                custom_stone_quantities(selected.len(), settings.average_quantity, &mut rng)
                    .into_iter()
                    .map(|units| 127 - units)
                    .collect()
            } else {
                (0..selected.len())
                    .map(|i| {
                        if i < adult_target {
                            draw_adult(&mut rng)
                        } else {
                            84
                        }
                    })
                    .collect()
            };
            for ((x, y), id) in selected.into_iter().zip(ids) {
                layer.objects.push((index(side, x, y).unwrap(), id));
                for (_, i) in disc(side, (x, y), 2) {
                    tree_clearance[i] = true;
                    stone_clearance[i] = true;
                }
                if stone {
                    for (_, i) in disc(side, (x, y), 3) {
                        stone_clearance[i] = true;
                    }
                }
                for &(dx, dy) in footprint {
                    let i = index(side, x + dx, y + dy).unwrap();
                    occupied[i] = true;
                    if stone {
                        layer.stone_access.push(i);
                    }
                }
            }
        }
    }
    if settings.forest_enabled {
        layer.checks.push(IslandCheck {
            label: "Forêt de départ complète par joueur",
            passed: forest_ok,
        });
    }
    if settings.stones_enabled {
        layer.checks.push(IslandCheck {
            label: "Pierres de départ complètes par joueur",
            passed: stones_ok,
        });
    }
    layer
}
