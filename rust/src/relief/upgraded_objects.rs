//! Standard Upgraded forests and static decoration without optional bonuses.

use super::{
    content::LegacyObjectOverrides,
    player_starts::{dilate, hex_distance, index, Point, HEX},
    quota_seed,
    seed_stream::SeedStream,
    DecorationFamily, DecorationProfile, EngineMode, PlayerStarts, SaplingPlacement, StoneProfile,
    TreeProfile,
};

const ADULTS: [u8; 12] = [68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 80, 81];
const WEIGHTS: [u16; 12] = [236, 226, 191, 200, 187, 185, 202, 195, 193, 213, 351, 356];
const DESERT: [u8; 3] = [20, 64, 65];

struct Decoration {
    family: DecorationFamily,
    ids: &'static [u8],
    support: u8,
    low: usize,
    high: usize,
}

const DECOR: [Decoration; 16] = [
    Decoration {
        family: DecorationFamily::BigStones,
        ids: &[1, 2, 3, 4, 5, 6, 7, 8],
        support: 16,
        low: 253,
        high: 245,
    },
    Decoration {
        family: DecorationFamily::DecorativeStones,
        ids: &[9, 10, 11, 12],
        support: 16,
        low: 129,
        high: 128,
    },
    Decoration {
        family: DecorationFamily::BorderStones,
        ids: &[13, 14, 15, 16, 17, 18, 19, 20],
        support: 16,
        low: 243,
        high: 225,
    },
    Decoration {
        family: DecorationFamily::SmallStones,
        ids: &[21, 22, 23, 24, 25, 26, 27, 28],
        support: 16,
        low: 233,
        high: 236,
    },
    Decoration {
        family: DecorationFamily::Bushes,
        ids: &[57, 58, 59, 60, 61],
        support: 16,
        low: 137,
        high: 141,
    },
    Decoration {
        family: DecorationFamily::Cacti,
        ids: &[45, 46, 47, 48],
        support: 64,
        low: 26,
        high: 20,
    },
    Decoration {
        family: DecorationFamily::DeadTrees,
        ids: &[43, 44],
        support: 64,
        low: 5,
        high: 6,
    },
    Decoration {
        family: DecorationFamily::Graves,
        ids: &[34],
        support: 16,
        low: 29,
        high: 32,
    },
    Decoration {
        family: DecorationFamily::Skeletons,
        ids: &[49],
        support: 64,
        low: 3,
        high: 3,
    },
    Decoration {
        family: DecorationFamily::SmallBushes,
        ids: &[53, 54, 55, 56],
        support: 16,
        low: 110,
        high: 115,
    },
    Decoration {
        family: DecorationFamily::SmallFlowers,
        ids: &[50, 51, 52],
        support: 16,
        low: 87,
        high: 87,
    },
    Decoration {
        family: DecorationFamily::SmallPlants,
        ids: &[35, 36, 37],
        support: 16,
        low: 87,
        high: 87,
    },
    Decoration {
        family: DecorationFamily::Stumps,
        ids: &[41, 42],
        support: 16,
        low: 55,
        high: 59,
    },
    Decoration {
        family: DecorationFamily::Toadstools,
        ids: &[38, 39, 40],
        support: 16,
        low: 91,
        high: 83,
    },
    Decoration {
        family: DecorationFamily::Wrecks,
        ids: &[29, 30, 31, 32, 33],
        support: 48,
        low: 6,
        high: 6,
    },
    Decoration {
        family: DecorationFamily::Reeds,
        ids: &[62, 63, 64, 65, 66, 67],
        support: 80,
        low: 2,
        high: 1,
    },
];

const GRASS_VARIANTS: &[u8] = &[16, 18, 19, 24];

fn replaces_legacy_decoration(spec: &Decoration, profile: DecorationProfile) -> bool {
    profile.rate(spec.family) != 100.0 || (profile.grass_variants && spec.support == 16)
}

pub(super) fn replaces_legacy_decoration_id(id: u8, profile: DecorationProfile) -> bool {
    DECOR
        .iter()
        .any(|spec| replaces_legacy_decoration(spec, profile) && spec.ids.contains(&id))
}

pub(super) struct ObjectPass<'a> {
    side: usize,
    seed: u32,
    terrain: &'a [u8],
    core: Vec<bool>,
    collision: Option<Vec<bool>>,
    support: [usize; 256],
    grass_variants: bool,
    pub(super) objects: Vec<u8>,
}

impl<'a> ObjectPass<'a> {
    pub(super) fn new(
        side: usize,
        seed: u32,
        terrain: &'a [u8],
        starts: Option<&PlayerStarts>,
        reservation: Option<&[bool]>,
    ) -> Self {
        let mut core = vec![false; terrain.len()];
        if let Some(starts) = starts {
            for &(x, y) in starts.positions.iter().flatten() {
                core[y as usize * side + x as usize] = true;
            }
        }
        let mut core = dilate(&core, side, 14);
        if let Some(reserved) = reservation {
            for (dst, &src) in core.iter_mut().zip(reserved) {
                *dst |= src;
            }
        }
        let mut support = [0; 256];
        for row in 1..side - 1 {
            for i in row * side + 1..(row + 1) * side - 1 {
                if !core[i] {
                    support[usize::from(terrain[i])] += 1;
                }
            }
        }
        Self {
            side,
            seed,
            terrain,
            core,
            collision: reservation.map(|_| vec![false; terrain.len()]),
            support,
            grass_variants: false,
            objects: vec![0; terrain.len()],
        }
    }

    pub(super) fn set_grass_variants(&mut self, enabled: bool) {
        self.grass_variants = enabled;
    }

    fn grass_support(&self) -> &[u8] {
        if self.grass_variants {
            GRASS_VARIANTS
        } else {
            &[16]
        }
    }

    pub(super) fn seed_start_objects(&mut self, bonus: &super::start_objects::StartObjectLayer) {
        if bonus.objects.is_empty() {
            return;
        }
        let collision = self
            .collision
            .get_or_insert_with(|| vec![false; self.objects.len()]);
        for &(i, id) in &bonus.objects {
            self.objects[i] = id;
            let center = ((i % self.side) as i32, (i / self.side) as i32);
            for (j, _) in disk(self.side, center, 2) {
                collision[j] = true;
            }
        }
    }

    fn quota(&self, channel: &str, base: f64, ids: &[u8], rate: f64) -> usize {
        let supports = if ids == [16] {
            self.grass_support()
        } else {
            ids
        };
        let support: usize = supports
            .iter()
            .map(|&id| self.support[usize::from(id)])
            .sum();
        let reference: usize = ids
            .iter()
            .map(|&id| match id {
                7 => 66023,
                16 => 305350,
                20 => 6334,
                48 => 17408,
                64 => 12983,
                65 => 4040,
                80 => 101,
                _ => unreachable!("Preset object quota support"),
            })
            .sum();
        let expected = base * support as f64 / reference as f64 * rate / 100.0;
        expected.floor() as usize
            + usize::from(quota_seed::uniform(self.seed, channel) < expected.fract())
    }

    pub(super) fn trees(&mut self, rng: &mut SeedStream, semantic: bool) {
        let grass: Vec<_> = self
            .terrain
            .iter()
            .zip(&self.core)
            .map(|(&id, &reserved)| self.grass_support().contains(&id) && !reserved)
            .collect();
        let points: Vec<_> = (0..grass.len()).filter(|&i| grass[i]).collect();
        let adult_target = self.quota("trees.pool", 2736.0, &[16], 100.0);
        let sapling_rate = if semantic {
            39.0
        } else {
            1067.0 / 2736.0 * 100.0
        };
        let saplings = self.quota("trees.saplings", 2736.0, &[16], sapling_rate);
        let clustered = (adult_target as f64 * 30.0 / 100.0).round_ties_even() as usize;
        let mut forest = vec![false; grass.len()];
        let mut inner = vec![false; grass.len()];
        let mut centers = Vec::new();
        if clustered > 0 && !points.is_empty() {
            let count =
                ((clustered as f64 / 21.6).round_ties_even() as usize).clamp(1, points.len());
            for selected in rng.choice(points.len(), count) {
                let i = points[selected];
                let center = ((i % self.side) as i32, (i / self.side) as i32);
                let radius = 7 + rng.below(6) as i32;
                centers.push(center);
                for (j, distance) in disk(self.side, center, radius) {
                    if grass[j] {
                        forest[j] = true;
                        if distance <= 4.max(radius - 2) {
                            inner[j] = true;
                        }
                    }
                }
            }
        }
        let draw = adult_tree_draw();
        let mut adults = self.place(rng, clustered, 3, |i| inner[i], &draw);
        adults += self.place(rng, clustered - adults, 3, |i| forest[i], &draw);
        adults += self.place(
            rng,
            adult_target - adults,
            2,
            |i| grass[i] && !forest[i],
            &draw,
        );
        self.place(rng, adult_target - adults, 2, |i| grass[i], &draw);

        let clustered_saplings = (saplings as f64 * 0.76).round_ties_even() as usize;
        let mut placed = self.place(rng, clustered_saplings, 3, |i| inner[i], |_| 84);
        placed += self.place(rng, saplings - placed, 3, |i| forest[i], |_| 84);
        if placed < saplings {
            for center in centers {
                for (i, _) in disk(self.side, center, 16) {
                    forest[i] |= grass[i];
                }
            }
            self.place(rng, saplings - placed, 3, |i| forest[i], |_| 84);
        }

        let desert: Vec<_> = self
            .terrain
            .iter()
            .zip(&self.core)
            .map(|(&id, &reserved)| DESERT.contains(&id) && !reserved)
            .collect();
        let palms = self.quota("trees.palms", 8.0, &DESERT, 100.0);
        self.place(rng, palms, 2, |i| desert[i], |r| 78 + r.below(2) as u8);
    }

    pub(super) fn custom_trees(
        &mut self,
        rng: &mut SeedStream,
        profile: TreeProfile,
        engine: EngineMode,
        players: usize,
    ) {
        let upgraded = engine == EngineMode::Upgraded;
        let (adult_base, palm_base, palm_support): (f64, f64, &[u8]) = if upgraded {
            (2736.0, 8.0, &DESERT)
        } else if players <= 8 {
            (2702.0, 22.0, &[64])
        } else {
            (2678.0, 19.0, &[64])
        };
        let pool = self.quota("trees.pool", adult_base, &[16], profile.base_quota_percent);
        let saplings = profile.saplings;
        let (adult_target, small_target) = if !saplings.enabled {
            (pool, 0)
        } else if saplings.in_global_pool {
            let small = share(pool, saplings.global_share_percent);
            (pool - small, small)
        } else {
            (
                pool,
                self.quota("trees.saplings", adult_base, &[16], saplings.quota_percent),
            )
        };
        let grass: Vec<_> = (0..self.terrain.len())
            .map(|i| self.grass_support().contains(&self.terrain[i]) && !self.core[i])
            .collect();
        let forest_settings = profile.forests;
        let clustered = if forest_settings.enabled {
            share(adult_target, forest_settings.share_percent)
        } else {
            0
        };
        let mut forest = vec![false; grass.len()];
        let mut inner = vec![false; grass.len()];
        let mut regions = Vec::new();
        if clustered > 0 {
            let points: Vec<_> = (0..grass.len())
                .filter(|&i| {
                    grass[i]
                        && self.objects[i] == 0
                        && !self.collision.as_ref().is_some_and(|mask| mask[i])
                })
                .collect();
            let count = ((clustered as f64 / forest_settings.trees_per_forest).round_ties_even()
                as usize)
                .max(1)
                .min(points.len());
            for selected in rng.choice(points.len(), count) {
                let i = points[selected];
                let center = ((i % self.side) as i32, (i / self.side) as i32);
                let radius = if upgraded {
                    7 + rng.below(6) as i32
                } else {
                    12
                };
                let inner_radius = if upgraded {
                    (radius - 2).max(4)
                } else {
                    radius
                };
                for (j, distance) in disk(self.side, center, radius) {
                    if grass[j] {
                        forest[j] = true;
                        inner[j] |= distance <= inner_radius;
                    }
                }
                regions.push((center, inner_radius));
            }
        }
        let draw = adult_tree_draw();
        let mut clustered_placed = if upgraded && forest_settings.variation_percent == 0.0 {
            self.place(rng, clustered, 3, |i| inner[i], &draw)
        } else {
            let quotas = group_quotas(
                rng,
                clustered,
                regions.len(),
                forest_settings.variation_percent,
            );
            regions
                .iter()
                .zip(quotas)
                .map(|(&(center, radius), quota)| {
                    let points = disk(self.side, center, radius)
                        .map(|(i, _)| i)
                        .filter(|&i| {
                            grass[i]
                                && self.objects[i] == 0
                                && !self.collision.as_ref().is_some_and(|mask| mask[i])
                        })
                        .collect::<Vec<_>>();
                    self.place_points(rng, quota, 3, &points, &draw)
                })
                .sum()
        };
        if upgraded {
            clustered_placed +=
                self.place(rng, clustered - clustered_placed, 3, |i| forest[i], &draw);
        }
        let adults = clustered_placed
            + self.place(
                rng,
                adult_target - clustered_placed,
                3,
                |i| grass[i] && !forest[i],
                &draw,
            );
        self.place(rng, adult_target - adults, 3, |i| grass[i], &draw);

        match saplings.placement {
            SaplingPlacement::Everywhere => {
                self.place(rng, small_target, 3, |i| grass[i], |_| 84);
            }
            SaplingPlacement::OutsideForests => {
                self.place(rng, small_target, 3, |i| grass[i] && !forest[i], |_| 84);
            }
            SaplingPlacement::ForestsOnly => {
                let clustered = if upgraded {
                    share(small_target, 76.0)
                } else {
                    0
                };
                let mut placed = self.place(rng, clustered, 3, |i| inner[i], |_| 84);
                placed += self.place(rng, small_target - placed, 3, |i| forest[i], |_| 84);
                if upgraded && placed < small_target {
                    for (center, _) in regions {
                        for (i, _) in disk(self.side, center, 16) {
                            forest[i] |= grass[i];
                        }
                    }
                    self.place(rng, small_target - placed, 3, |i| forest[i], |_| 84);
                }
            }
        }
        let palms = self.quota(
            "trees.palms",
            palm_base,
            palm_support,
            profile.palm_quota_percent,
        );
        let desert: Vec<_> = (0..self.terrain.len())
            .map(|i| palm_support.contains(&self.terrain[i]) && !self.core[i])
            .collect();
        self.place(rng, palms, 3, |i| desert[i], |r| 78 + r.below(2) as u8);
    }

    pub(super) fn legacy_objects(
        side: usize,
        terrain: &'a [u8],
        protected: &[bool],
        collision: Vec<bool>,
        objects: &mut Vec<u8>,
        custom: LegacyObjectOverrides,
    ) {
        let mut pass = Self::new(side, custom.seed, terrain, None, Some(protected));
        std::mem::swap(&mut pass.objects, objects);
        pass.collision = Some(collision);
        let mut rng = SeedStream::from_seed(custom.seed);
        pass.set_grass_variants(
            custom
                .decorations
                .is_some_and(|profile| profile.grass_variants),
        );
        if let Some(profile) = custom.trees {
            pass.custom_trees(&mut rng, profile, EngineMode::Classic, custom.players);
        }
        if let Some(profile) = custom.stones {
            let access = pass.stones(&mut rng, EngineMode::Classic, custom.players, Some(profile));
            if let Some(collision) = &mut pass.collision {
                for (blocked, occupied) in collision.iter_mut().zip(access) {
                    *blocked |= occupied;
                }
            }
        }
        if let Some(profile) = custom.decorations {
            pass.decorate(&mut rng, custom.players, profile, EngineMode::Classic);
        }
        std::mem::swap(&mut pass.objects, objects);
    }

    fn place(
        &mut self,
        rng: &mut SeedStream,
        target: usize,
        clearance: i32,
        allowed: impl Fn(usize) -> bool,
        id: impl Fn(&mut SeedStream) -> u8,
    ) -> usize {
        if target == 0 {
            return 0;
        }
        let candidates: Vec<_> = (0..self.terrain.len())
            .filter(|&i| {
                self.objects[i] == 0
                    && allowed(i)
                    && !self.collision.as_ref().is_some_and(|mask| mask[i])
            })
            .collect();
        self.place_points(rng, target, clearance, &candidates, id)
    }

    fn place_points(
        &mut self,
        rng: &mut SeedStream,
        target: usize,
        clearance: i32,
        candidates: &[usize],
        id: impl Fn(&mut SeedStream) -> u8,
    ) -> usize {
        if target == 0 {
            return 0;
        }
        let mut placed = 0;
        for selected in rng.permutation(candidates.len()) {
            let i = candidates[selected];
            let center = ((i % self.side) as i32, (i / self.side) as i32);
            if self.collision.as_ref().is_some_and(|mask| mask[i])
                || disk(self.side, center, clearance - 1).any(|(j, _)| self.objects[j] != 0)
            {
                continue;
            }
            self.objects[i] = id(rng);
            if let Some(mask) = &mut self.collision {
                for (j, _) in disk(self.side, center, 2) {
                    mask[j] = true;
                }
            }
            placed += 1;
            if placed == target {
                break;
            }
        }
        placed
    }

    pub(super) fn decorate(
        &mut self,
        rng: &mut SeedStream,
        players: usize,
        profile: DecorationProfile,
        engine: EngineMode,
    ) {
        for family in &DECOR {
            if engine == EngineMode::Classic && !replaces_legacy_decoration(family, profile) {
                continue;
            }
            let base = if players <= 8 {
                family.low
            } else {
                family.high
            };
            let target = self.quota(
                &format!("decor.{}", family.family.key()),
                base as f64,
                &[family.support],
                profile.rate(family.family),
            );
            if target == 0 {
                continue;
            }
            let supports = if family.support == 16 {
                self.grass_support()
            } else {
                std::slice::from_ref(&family.support)
            };
            let allowed: Vec<_> = self
                .terrain
                .iter()
                .zip(&self.core)
                .map(|(&id, &reserved)| supports.contains(&id) && !reserved)
                .collect();
            self.place(
                rng,
                target,
                1,
                |i| allowed[i],
                |r| family.ids[r.below(family.ids.len())],
            );
        }
        let reefs = self.quota(
            "decor.reefs",
            20.0,
            &[7],
            profile.rate(DecorationFamily::Reefs),
        );
        if reefs == 0 {
            return;
        }
        let sea: Vec<_> = self
            .terrain
            .iter()
            .enumerate()
            .map(|(i, &id)| {
                if id != 7 || self.collision.is_some() && self.core[i] {
                    return false;
                }
                let (x, y) = ((i % self.side) as i32, (i / self.side) as i32);
                HEX.into_iter().all(|(dx, dy)| {
                    index(self.side, x + dx, y + dy).is_none_or(|j| self.terrain[j] <= 7)
                })
            })
            .collect();
        self.place(rng, reefs, 1, |i| sea[i], |r| 111 + r.below(4) as u8);
    }
}
pub(super) fn adult_tree_draw() -> impl Fn(&mut SeedStream) -> u8 {
    let sum: f64 = WEIGHTS.iter().map(|&w| f64::from(w)).sum();
    let mut cdf = Vec::new();
    let mut cumulative = 0.0;
    for &weight in &WEIGHTS {
        cumulative += f64::from(weight) / sum;
        cdf.push(cumulative);
    }
    for value in &mut cdf {
        *value /= cumulative;
    }
    move |rng: &mut SeedStream| {
        let value = rng.uniform(0.0, 1.0);
        ADULTS[cdf.partition_point(|&cutoff| cutoff <= value)]
    }
}

fn share(total: usize, percent: f64) -> usize {
    (total as f64 * percent / 100.0).round_ties_even() as usize
}

fn group_quotas(rng: &mut SeedStream, total: usize, count: usize, variation: f64) -> Vec<usize> {
    if count == 0 {
        return Vec::new();
    }
    if variation == 0.0 {
        return (0..count)
            .map(|i| total / count + usize::from(i < total % count))
            .collect();
    }
    let spread = variation / 100.0;
    let weights: Vec<_> = (0..count)
        .map(|_| rng.uniform((1.0 - spread).max(0.01), 1.0 + spread))
        .collect();
    let sum: f64 = weights.iter().sum();
    let expected: Vec<_> = weights
        .into_iter()
        .map(|weight| total as f64 * weight / sum)
        .collect();
    let mut quotas: Vec<_> = expected.iter().map(|n| n.floor() as usize).collect();
    let remaining = total - quotas.iter().sum::<usize>();
    let mut order: Vec<_> = (0..count).collect();
    order.sort_by(|&a, &b| {
        expected[b]
            .fract()
            .total_cmp(&expected[a].fract())
            .then(a.cmp(&b))
    });
    for index in order.into_iter().take(remaining) {
        quotas[index] += 1;
    }
    quotas
}

pub(super) const STONE_FOOTPRINT: [Point; 7] =
    [(-1, -1), (0, -1), (-1, 0), (0, 0), (1, 0), (0, 1), (1, 1)];

struct StonePass<'a> {
    side: usize,
    objects: &'a [u8],
    grass: &'a [bool],
    blocked: Vec<bool>,
    covered: Vec<bool>,
    collision: Option<&'a [bool]>,
    anchors: Vec<usize>,
}

impl StonePass<'_> {
    fn place(
        &mut self,
        rng: &mut SeedStream,
        target: usize,
        region: impl Fn(usize) -> bool,
    ) -> usize {
        let candidates: Vec<_> = (0..self.objects.len())
            .filter(|&i| self.grass[i] && self.objects[i] == 0 && region(i))
            .collect();
        self.place_candidates(rng, target, &candidates)
    }

    fn place_group(
        &mut self,
        rng: &mut SeedStream,
        target: usize,
        center: Point,
        radius: i32,
    ) -> usize {
        let candidates: Vec<_> = disk(self.side, center, radius)
            .map(|(i, _)| i)
            .filter(|&i| self.grass[i] && self.objects[i] == 0)
            .collect();
        self.place_candidates(rng, target, &candidates)
    }

    fn place_candidates(
        &mut self,
        rng: &mut SeedStream,
        target: usize,
        candidates: &[usize],
    ) -> usize {
        let initial = self.anchors.len();
        for selected in rng.permutation(candidates.len()) {
            if self.anchors.len() - initial >= target {
                break;
            }
            let i = candidates[selected];
            if self.blocked[i] {
                continue;
            }
            let point = ((i % self.side) as i32, (i / self.side) as i32);
            let mut cells = [0; 7];
            let interior = 1..self.side as i32 - 1;
            let valid = STONE_FOOTPRINT
                .iter()
                .zip(&mut cells)
                .all(|(&(dx, dy), cell)| {
                    let (x, y) = (point.0 + dx, point.1 + dy);
                    if !interior.contains(&x) || !interior.contains(&y) {
                        return false;
                    }
                    *cell = y as usize * self.side + x as usize;
                    self.grass[*cell]
                        && self.objects[*cell] == 0
                        && !self.covered[*cell]
                        && !self.collision.is_some_and(|mask| mask[*cell])
                });
            if valid {
                self.anchors.push(i);
                for i in cells {
                    self.covered[i] = true;
                }
                for (j, _) in disk(self.side, point, 3) {
                    self.blocked[j] = true;
                }
            }
        }
        self.anchors.len() - initial
    }
}

impl ObjectPass<'_> {
    pub(super) fn stones(
        &mut self,
        rng: &mut SeedStream,
        engine: EngineMode,
        players: usize,
        custom: Option<StoneProfile>,
    ) -> Vec<bool> {
        let upgraded = engine == EngineMode::Upgraded;
        let profile = custom.unwrap_or_else(|| StoneProfile::preset(engine));
        let base = if upgraded {
            1683.0
        } else if players <= 8 {
            1590.0
        } else {
            1604.0
        };
        let target = self.quota(
            "stones.anchors",
            base,
            &[16],
            profile.anchor_density_percent,
        );
        let cluster_target = if profile.groups_enabled {
            share(target, profile.group_share_percent)
        } else {
            0
        };
        // The native route consumes RNG even if a small map rounds the quota down to zero.
        if custom.is_some() && target == 0 {
            return vec![false; self.objects.len()];
        }
        let grass: Vec<_> = self
            .terrain
            .iter()
            .zip(&self.core)
            .map(|(&id, &reserved)| self.grass_support().contains(&id) && !reserved)
            .collect();
        let candidates: Vec<_> = (0..grass.len())
            .filter(|&i| grass[i] && self.objects[i] == 0)
            .collect();
        let trees: Vec<_> = self
            .objects
            .iter()
            .map(|&id| matches!(id, 43 | 44 | 68..=81 | 84))
            .collect();
        let mut blocked = dilate(&trees, self.side, 2);
        // Bonus anchors have already been placed. Keep the same spacing
        // between a global stone and a bonus stone as within the global layer.
        for (i, &id) in self.objects.iter().enumerate() {
            if (115..=126).contains(&id) {
                let center = ((i % self.side) as i32, (i / self.side) as i32);
                for (j, _) in disk(self.side, center, 3) {
                    blocked[j] = true;
                }
            }
        }
        if let Some(mask) = &self.collision {
            for (dst, &src) in blocked.iter_mut().zip(mask) {
                *dst |= src;
            }
        }
        let mut pass = StonePass {
            side: self.side,
            objects: &self.objects,
            grass: &grass,
            blocked,
            covered: vec![false; grass.len()],
            collision: self.collision.as_deref(),
            anchors: Vec::new(),
        };
        let mut groups = Vec::new();
        let mut cluster_region = vec![false; grass.len()];
        let count = ((cluster_target as f64 / profile.stones_per_group).ceil() as usize)
            .min(candidates.len());
        for selected in rng.choice(candidates.len(), count) {
            let i = candidates[selected];
            let center = ((i % self.side) as i32, (i / self.side) as i32);
            let radius = 4 + rng.below(9) as i32;
            for (j, _) in disk(self.side, center, radius) {
                cluster_region[j] |= grass[j];
            }
            groups.push((center, radius));
        }
        let mut clustered = 0;
        let quotas = group_quotas(rng, cluster_target, count, profile.variation_percent);
        for ((center, radius), quota) in groups.into_iter().zip(quotas) {
            clustered += pass.place_group(rng, quota, center, radius);
        }
        if clustered < cluster_target {
            clustered += pass.place(rng, cluster_target - clustered, |i| cluster_region[i]);
        }
        let mut placed = clustered + pass.place(rng, target - clustered, |i| !cluster_region[i]);
        if placed < target {
            placed += pass.place(rng, target - placed, |_| true);
        }
        let anchors = pass.anchors;
        let spent = rng.binomial_small(placed, 0.01125);
        let mut exhausted = vec![false; placed];
        if spent > 0 {
            for i in rng.choice(placed, spent) {
                exhausted[i] = true;
            }
        }
        let active = placed - spent;
        let stock = if upgraded
            && profile.anchor_density_percent == 100.0
            && profile.average_quantity == 10.0
        {
            stone_quantities(active, rng)
        } else {
            custom_stone_quantities(active, profile.average_quantity, rng)
        };
        let mut next = stock.into_iter();
        let mut access = vec![false; self.objects.len()];
        for (i, exhausted) in anchors.into_iter().zip(exhausted) {
            let quantity = if exhausted { 0 } else { next.next().unwrap() };
            self.objects[i] = 127 - quantity;
            if quantity > 0 {
                let (x, y) = ((i % self.side) as i32, (i / self.side) as i32);
                for (dx, dy) in STONE_FOOTPRINT {
                    access[index(self.side, x + dx, y + dy).unwrap()] = true;
                }
            }
        }
        access
    }
}

fn stone_quantities(count: usize, rng: &mut SeedStream) -> Vec<u8> {
    let cdf: Vec<_> = (1..=12)
        .scan(0.0, |sum, q| {
            *sum += f64::from(q * q) / 650.0;
            Some(*sum)
        })
        .collect();
    let mut quantities: Vec<_> = (0..count)
        .map(|_| {
            let value = rng.uniform(0.0, 1.0) * cdf[11];
            1 + cdf.partition_point(|&cutoff| cutoff <= value) as u8
        })
        .collect();
    let protected = if count >= 12 {
        quantities[..12].copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
        12
    } else {
        0
    };
    balance_stone_stock(&mut quantities, 10 * count as i32, protected, rng);
    quantities
}

pub(super) fn custom_stone_quantities(count: usize, mean: f64, rng: &mut SeedStream) -> Vec<u8> {
    if count == 0 {
        return Vec::new();
    }
    let target = (mean * count as f64).round_ties_even() as i32;
    if target == count as i32 || target == 12 * count as i32 {
        return vec![(target as usize / count) as u8; count];
    }
    let mean = f64::from(target) / count as f64;
    let weights = |tilt: f64| {
        std::array::from_fn::<_, 12, _>(|i| {
            let centered = (i + 1) as f64 - 6.5;
            libm::exp(tilt * centered - tilt.abs() * 5.5)
        })
    };
    let (mut lower, mut upper) = (-20.0, 20.0);
    for _ in 0..80 {
        let tilt = (lower + upper) / 2.0;
        let weights = weights(tilt);
        let average = weights
            .iter()
            .enumerate()
            .map(|(i, w)| (i + 1) as f64 * w)
            .sum::<f64>()
            / weights.iter().sum::<f64>();
        if average < mean {
            lower = tilt;
        } else {
            upper = tilt;
        }
    }
    let mut cdf = if mean == 6.5 {
        [1.0; 12]
    } else {
        weights((lower + upper) / 2.0)
    };
    for i in 1..cdf.len() {
        cdf[i] += cdf[i - 1];
    }
    let mut quantities = (0..count)
        .map(|_| {
            let value = rng.uniform(0.0, cdf[11]);
            1 + cdf.partition_point(|&cutoff| cutoff <= value) as u8
        })
        .collect::<Vec<_>>();
    balance_stone_stock(&mut quantities, target, 0, rng);
    quantities
}

fn balance_stone_stock(quantities: &mut [u8], target: i32, protected: usize, rng: &mut SeedStream) {
    let mut difference = target - quantities.iter().map(|&q| i32::from(q)).sum::<i32>();
    while difference != 0 {
        let delta = difference.signum();
        let eligible_from = |minimum| {
            quantities
                .iter()
                .enumerate()
                .skip(minimum)
                .filter_map(|(i, &q)| (1..=12).contains(&(i32::from(q) + delta)).then_some(i))
                .collect::<Vec<_>>()
        };
        let mut eligible = eligible_from(protected);
        if eligible.is_empty() {
            eligible = eligible_from(0);
        }
        let selected = eligible[rng.below(eligible.len())];
        quantities[selected] = (i32::from(quantities[selected]) + delta) as u8;
        difference -= delta;
    }
}

fn disk(side: usize, (x, y): Point, radius: i32) -> impl Iterator<Item = (usize, i32)> {
    let width = side as i32;
    ((y - radius).max(0)..=(y + radius).min(width - 1)).flat_map(move |ny| {
        ((x - radius).max(0)..=(x + radius).min(width - 1)).filter_map(move |nx| {
            let distance = hex_distance((x, y), (nx, ny));
            (distance <= radius).then_some((ny as usize * side + nx as usize, distance))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expanded_grass_support_is_shared_by_the_three_object_passes() {
        let side = 128;
        let seed = 43;
        // The right half is rocky detail and must stay outside the grass support.
        let terrain: Vec<_> = (0..side * side)
            .map(|i| {
                if i % side < side / 2 {
                    [18, 19, 24][i % 3]
                } else {
                    34
                }
            })
            .collect();
        let generate = |expanded| {
            let mut rng = SeedStream::from_seed(seed);
            let mut pass = ObjectPass::new(side, seed, &terrain, None, None);
            pass.set_grass_variants(expanded);
            let engine = EngineMode::Upgraded;
            pass.custom_trees(&mut rng, TreeProfile::preset(engine), engine, 4);
            pass.decorate(&mut rng, 4, DecorationProfile::preset(engine), engine);
            pass.stones(&mut rng, engine, 4, None);
            pass.objects
        };
        assert!(generate(false).iter().all(|&id| id == 0));
        let expanded = generate(true);
        assert!(expanded.iter().any(|id| ADULTS.contains(id)));
        assert!(expanded.iter().any(|id| (1..=28).contains(id)));
        assert!(expanded.iter().any(|id| (115..=126).contains(id)));
        assert!(expanded
            .iter()
            .zip(&terrain)
            .all(|(&id, &ground)| id == 0 || ground != 34));
    }

    #[test]
    fn custom_stone_stock_has_the_requested_total_without_forced_states() {
        let mut rng = SeedStream::from_seed(22);
        for mean in [1.0, 1.5, 6.5, 9.5, 11.5, 12.0] {
            let quantities = custom_stone_quantities(101, mean, &mut rng);
            assert!(quantities.iter().all(|q| (1..=12).contains(q)));
            assert_eq!(
                quantities.iter().map(|&q| i32::from(q)).sum::<i32>(),
                (101.0_f64 * mean).round_ties_even() as i32
            );
        }
        let uniform = custom_stone_quantities(1024, 6.5, &mut rng);
        assert!((1..=12).all(|q| uniform.contains(&q)));
        assert_eq!(custom_stone_quantities(2, 1.0, &mut rng), vec![1; 2]);
        assert_eq!(custom_stone_quantities(2, 12.0, &mut rng), vec![12; 2]);
    }

    #[test]
    fn custom_sapling_pools_and_forest_placement_are_applied() {
        let terrain = vec![16; 128 * 128];
        let seed = 42;
        let generate = |profile| {
            let mut pass = ObjectPass::new(128, seed, &terrain, None, None);
            pass.custom_trees(
                &mut SeedStream::from_seed(seed),
                profile,
                EngineMode::Upgraded,
                4,
            );
            pass.objects
        };
        let mut profile = TreeProfile::preset(EngineMode::Upgraded);
        profile.forests.enabled = false;
        profile.saplings.in_global_pool = true;
        profile.saplings.global_share_percent = 100.0;
        assert!(generate(profile).iter().all(|&id| id == 0));
        profile.saplings.placement = SaplingPlacement::OutsideForests;
        let outside = generate(profile);
        assert!(outside.contains(&84));
        assert!(outside.iter().all(|&id| id == 0 || id == 84));

        profile.forests.enabled = true;
        profile.forests.share_percent = 100.0;
        profile.forests.trees_per_forest = 5.0;
        profile.saplings.global_share_percent = 20.0;
        profile.saplings.placement = SaplingPlacement::ForestsOnly;
        let uniform = generate(profile);
        profile.forests.variation_percent = 75.0;
        let varied = generate(profile);
        assert!(varied.contains(&84));
        assert!(varied.iter().any(|id| ADULTS.contains(id)));
        assert_ne!(uniform, varied);
        assert_eq!(varied, generate(profile));
    }
}
