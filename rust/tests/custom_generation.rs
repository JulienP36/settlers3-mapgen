use mapgen_edm::relief::{
    CustomResources, DecorationFamily, DepartureMode, EngineMode, Geography, IslandKind,
    MapRequest, MineralZoneAllocation, MineralZoneShape, MirrorMode, PlayerOptions, RiverAlgorithm,
    RiverProfile, SaplingPlacement, StartMineralsProfile, StartObjectsProfile, StartSwampProfile,
    SwampShape, TerrainFamily,
};

fn request(engine: EngineMode, geography: Geography) -> MapRequest {
    MapRequest {
        engine,
        custom_resources: None,
        side: 320,
        seed: 2026100817,
        geography,
        departure: DepartureMode::Automatic,
        mirror: MirrorMode::None,
        players: vec![PlayerOptions::default(); 2],
        random_team_count: 2,
    }
}

#[test]
fn preset_roundtrip_and_effective_edits_on_both_engines_and_geographies() {
    for engine in [EngineMode::Classic, EngineMode::Upgraded] {
        for geography in [
            Geography::Classic,
            Geography::Islands(IslandKind::IndividualSimplex),
        ] {
            let mut r = request(engine, geography);
            let standard = r.generate().unwrap();
            let preset = CustomResources::preset(engine);
            r.custom_resources = Some(preset.clone());
            assert_eq!(r.generate().unwrap().map.area(), standard.map.area());
            let mut edited = preset.clone();
            edited.minerals.occupancy_percent = 0.0;
            edited.fish.fill_percent = 0.0;
            r.custom_resources = Some(edited);
            let generated = r.generate().unwrap();
            assert!(generated
                .map
                .area()
                .chunks_exact(6)
                .all(|cell| cell[5] == 0));
            assert_ne!(standard.map.area(), generated.map.area());
            r.custom_resources = Some(preset);
            assert_eq!(r.generate().unwrap().map.area(), standard.map.area());
        }
    }
}

#[test]
fn invalid_mineral_shares_return_a_clear_error() {
    let mut r = request(EngineMode::Classic, Geography::Continental);
    let mut p = CustomResources::preset(r.engine);
    p.minerals.shares = [0.0; 5];
    r.custom_resources = Some(p);
    assert!(r.generate().err().unwrap().contains("part de minerai"));
}

#[test]
fn custom_rivers_use_the_selected_tracer_and_keep_default_maps_identical() {
    for geography in [
        Geography::Classic,
        Geography::Continental,
        Geography::Islands(IslandKind::IndividualSimplex),
    ] {
        for engine in [EngineMode::Classic, EngineMode::Upgraded] {
            let mut r = request(engine, geography);
            let standard = r.generate().unwrap();
            let preset = RiverProfile::preset(geography);
            let mut profile = CustomResources::preset(engine);
            profile.rivers = Some(preset);
            r.custom_resources = Some(profile);
            assert_eq!(r.generate().unwrap().map.area(), standard.map.area());
            let mut rivers = preset;
            rivers.rate_percent = 0.0;
            r.custom_resources.as_mut().unwrap().rivers = Some(rivers);
            let dry = r.generate().unwrap();
            assert!(dry
                .map
                .area()
                .chunks_exact(6)
                .all(|cell| !matches!(cell[1], 96..=99)));
            assert!(!dry
                .checks
                .iter()
                .any(|check| check.label == "Rivière sur chaque île"));
            assert_ne!(dry.map.area(), standard.map.area());

            rivers.rate_percent = 100.0;
            rivers.algorithm = match preset.algorithm {
                RiverAlgorithm::Classic => RiverAlgorithm::Improved,
                RiverAlgorithm::Improved => RiverAlgorithm::Classic,
            };
            r.custom_resources.as_mut().unwrap().rivers = Some(rivers);
            assert_ne!(r.generate().unwrap().map.area(), standard.map.area());
        }
    }
}

#[test]
fn secondary_terrain_rates_change_native_passes_on_all_geographies() {
    fn is_secondary(id: u8) -> bool {
        matches!(id, 18..=21 | 23..=24 | 34 | 64..=65 | 80..=81 | 144..=145)
    }

    for geography in [
        Geography::Classic,
        Geography::Continental,
        Geography::Islands(IslandKind::IndividualSimplex),
    ] {
        for engine in [EngineMode::Classic, EngineMode::Upgraded] {
            let mut r = request(engine, geography);
            // Romans have no mini-swamp package, so all secondary families can vanish.
            for player in &mut r.players {
                player.nation = 0;
            }
            let standard = r.generate().unwrap();
            let baseline = CustomResources::preset(engine);
            r.custom_resources = Some(baseline.clone());
            assert_eq!(r.generate().unwrap().map.area(), standard.map.area());
            let mut profile = baseline.clone();
            for family in TerrainFamily::ALL {
                profile.terrains.rate_mut(family).enabled = false;
            }
            r.custom_resources = Some(profile.clone());
            let bare = r.generate().unwrap();
            assert!(bare
                .map
                .area()
                .chunks_exact(6)
                .all(|cell| !is_secondary(cell[1])));
            assert_ne!(bare.map.area(), standard.map.area());

            let details = profile.terrains.rate_mut(TerrainFamily::Details);
            details.enabled = true;
            details.rate_percent = 500.0;
            r.custom_resources = Some(profile);
            let restored = r.generate().unwrap();
            assert!(restored
                .map
                .area()
                .chunks_exact(6)
                .any(|cell| matches!(cell[1], 18 | 19 | 34)));
            assert_eq!(restored.map.area(), r.generate().unwrap().map.area());
        }
    }
}

#[test]
fn tree_controls_apply_on_classic_continental_and_island_maps() {
    fn tree(id: u8) -> bool {
        matches!(id, 68..=81 | 84)
    }
    for geography in [
        Geography::Classic,
        Geography::Continental,
        Geography::Islands(IslandKind::IndividualSimplex),
    ] {
        for engine in [EngineMode::Classic, EngineMode::Upgraded] {
            let mut r = request(engine, geography);
            let standard = r.generate().unwrap();
            assert!(standard
                .map
                .area()
                .chunks_exact(6)
                .any(|cell| tree(cell[2])));
            let mut profile = CustomResources::preset(engine);
            profile.trees.base_quota_percent = 0.0;
            profile.trees.palm_quota_percent = 0.0;
            profile.trees.saplings.enabled = false;
            profile.trees.forests.enabled = false;
            r.custom_resources = Some(profile);
            let bare = r.generate().unwrap();
            assert!(bare.map.area().chunks_exact(6).all(|cell| !tree(cell[2])));

            let trees = &mut r.custom_resources.as_mut().unwrap().trees;
            trees.saplings.enabled = true;
            trees.saplings.quota_percent = 30.0;
            trees.saplings.placement = SaplingPlacement::Everywhere;
            let young = r.generate().unwrap();
            let cells: Vec<_> = young.map.area().chunks_exact(6).collect();
            assert!(cells.iter().any(|cell| cell[2] == 84));
            let targets = [
                84, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126,
            ];
            for (i, cell) in cells.iter().enumerate().filter(|(_, c)| c[2] == 84) {
                assert_eq!(cell[1], 16);
                let (x, y) = ((i % r.side) as i32, (i / r.side) as i32);
                for dy in -2_i32..=2 {
                    for dx in -2_i32..=2 {
                        if (dx != 0 || dy != 0) && dx.abs().max(dy.abs()).max((dx - dy).abs()) < 3 {
                            let (tx, ty) = (x + dx, y + dy);
                            if (0..r.side as i32).contains(&tx) && (0..r.side as i32).contains(&ty)
                            {
                                assert!(!targets
                                    .contains(&cells[ty as usize * r.side + tx as usize][2]));
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn construction_stone_controls_apply_on_all_geographies() {
    const FOOTPRINT: [(i32, i32); 7] = [(-1, -1), (0, -1), (-1, 0), (0, 0), (1, 0), (0, 1), (1, 1)];
    for geography in [
        Geography::Classic,
        Geography::Continental,
        Geography::Islands(IslandKind::IndividualSimplex),
    ] {
        for engine in [EngineMode::Classic, EngineMode::Upgraded] {
            let mut r = request(engine, geography);
            let mut profile = CustomResources::preset(engine);
            profile.stones.anchor_density_percent = 0.0;
            r.custom_resources = Some(profile.clone());
            let bare = r.generate().unwrap();
            assert!(bare
                .map
                .area()
                .chunks_exact(6)
                .all(|cell| !(115..=127).contains(&cell[2])));

            profile.stones.anchor_density_percent = 150.0;
            profile.stones.average_quantity = 9.5;
            profile.stones.groups_enabled = true;
            profile.stones.group_share_percent = 80.0;
            profile.stones.stones_per_group = 5.0;
            profile.stones.variation_percent = 50.0;
            r.custom_resources = Some(profile);
            let restored = r.generate().unwrap();
            let cells: Vec<_> = restored.map.area().chunks_exact(6).collect();
            let active: Vec<_> = cells
                .iter()
                .enumerate()
                .filter(|(_, c)| (115..=126).contains(&c[2]))
                .collect();
            assert!(!active.is_empty());
            let stock = active
                .iter()
                .map(|(_, c)| usize::from(127 - c[2]))
                .sum::<usize>();
            assert_eq!(
                stock,
                (9.5 * active.len() as f64).round_ties_even() as usize
            );
            for (i, _) in active {
                let (x, y) = ((i % r.side) as i32, (i / r.side) as i32);
                for (dx, dy) in FOOTPRINT {
                    let neighbor = cells[(y + dy) as usize * r.side + (x + dx) as usize];
                    assert_eq!(neighbor[1], 16);
                    assert_eq!(neighbor[4] & 1, 1);
                }
                for dy in -3_i32..=3 {
                    for dx in -3_i32..=3 {
                        let distance = dx.abs().max(dy.abs()).max((dx - dy).abs());
                        let (tx, ty) = (x + dx, y + dy);
                        if distance > 0
                            && distance < 4
                            && (0..r.side as i32).contains(&tx)
                            && (0..r.side as i32).contains(&ty)
                        {
                            let id = cells[ty as usize * r.side + tx as usize][2];
                            assert!(!(115..=126).contains(&id));
                            assert!(distance >= 3 || !matches!(id, 68..=81 | 84));
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn decoration_rates_work_for_both_engines_and_reefs_stay_in_deep_water() {
    for geography in [
        Geography::Classic,
        Geography::Continental,
        Geography::Islands(IslandKind::IndividualSimplex),
    ] {
        for engine in [EngineMode::Classic, EngineMode::Upgraded] {
            let mut r = request(engine, geography);
            let mut config = CustomResources::preset(engine);
            for family in DecorationFamily::ALL {
                *config.decorations.rate_mut(family) = 0.0;
            }
            // Legacy's native batch for IDs 2..12 spans two editor families.
            *config.decorations.rate_mut(DecorationFamily::BigStones) = 100.0;
            *config.decorations.rate_mut(DecorationFamily::Reefs) = 500.0;
            r.custom_resources = Some(config);
            let map = r.generate().unwrap();
            let cells: Vec<_> = map.map.area().chunks_exact(6).collect();
            assert!(cells.iter().any(|cell| (2..=8).contains(&cell[2])));
            assert!(cells.iter().all(|cell| !(9..=67).contains(&cell[2])));
            let reefs: Vec<_> = cells
                .iter()
                .enumerate()
                .filter(|(_, cell)| (111..=114).contains(&cell[2]))
                .collect();
            assert!(!reefs.is_empty());
            for (i, cell) in reefs {
                assert_eq!(cell[1], 7);
                let (x, y) = ((i % r.side) as i32, (i / r.side) as i32);
                for (dx, dy) in [(-1, -1), (0, -1), (-1, 0), (1, 0), (0, 1), (1, 1)] {
                    let (tx, ty) = (x + dx, y + dy);
                    if (0..r.side as i32).contains(&tx) && (0..r.side as i32).contains(&ty) {
                        assert!(cells[ty as usize * r.side + tx as usize][1] <= 7);
                    }
                }
            }
        }
    }
}

#[test]
fn island_mini_swamps_follow_the_configured_bonus_in_both_engines() {
    fn swamp_count(area: &[u8]) -> usize {
        area.chunks_exact(6)
            .filter(|cell| matches!(cell[1], 21 | 80 | 81))
            .count()
    }
    let geography = Geography::Islands(IslandKind::IndividualSimplex);
    for engine in [EngineMode::Classic, EngineMode::Upgraded] {
        let mut r = request(engine, geography);
        r.players[0].nation = 2;
        r.players[1].nation = 0;
        let mut profile = CustomResources::preset(engine);
        profile.terrains.rate_mut(TerrainFamily::Swamp).enabled = false;
        let mut swamp = StartSwampProfile {
            enabled: false,
            ..StartSwampProfile::preset(geography)
        };
        profile.start_swamp = Some(swamp);
        r.custom_resources = Some(profile.clone());
        let off = r.generate().unwrap();
        assert_eq!(swamp_count(off.map.area()), 0);
        assert!(off
            .checks
            .iter()
            .all(|check| check.label != "Marais sur les îles avec bonus actif"));

        swamp.enabled = true;
        swamp.shape = SwampShape::Hexagon;
        swamp.radius = 3;
        swamp.force_extended = true;
        profile.start_swamp = Some(swamp);
        r.custom_resources = Some(profile);
        let on = r.generate().unwrap();
        assert_eq!(swamp_count(on.map.area()), 37);
        assert_eq!(off.map.starts(), on.map.starts());
        assert!(on
            .checks
            .iter()
            .any(|check| check.label == "Marais sur les îles avec bonus actif" && check.passed));
    }
}

#[test]
fn island_forest_and_stone_bonuses_survive_zero_global_quotas_in_both_engines() {
    let geography = Geography::Islands(IslandKind::IndividualSimplex);
    for engine in [EngineMode::Classic, EngineMode::Upgraded] {
        let mut r = request(engine, geography);
        let mut profile = CustomResources::preset(engine);
        profile.trees.base_quota_percent = 0.0;
        profile.trees.palm_quota_percent = 0.0;
        profile.trees.saplings.enabled = false;
        profile.stones.anchor_density_percent = 0.0;
        r.custom_resources = Some(profile.clone());
        let off = r.generate().unwrap();
        assert!(off
            .map
            .area()
            .chunks_exact(6)
            .all(|cell| !matches!(cell[2], 68..=81 | 84 | 115..=127)));

        profile.start_objects = StartObjectsProfile {
            forest_enabled: true,
            adults: 6,
            saplings: 4,
            stones_enabled: true,
            anchors: 4,
            average_quantity: 8.5,
        };
        r.custom_resources = Some(profile);
        let on = r.generate().unwrap();
        let cells = on.map.area().chunks_exact(6).collect::<Vec<_>>();
        assert_eq!(on.map.starts(), off.map.starts());
        assert_eq!(
            cells
                .iter()
                .filter(|cell| matches!(cell[2], 68..=81))
                .count(),
            12
        );
        assert_eq!(cells.iter().filter(|cell| cell[2] == 84).count(), 8);
        let stones: Vec<_> = cells
            .iter()
            .enumerate()
            .filter(|(_, c)| (115..=126).contains(&c[2]))
            .collect();
        assert_eq!(stones.len(), 8);
        assert_eq!(
            stones
                .iter()
                .map(|(_, c)| usize::from(127 - c[2]))
                .sum::<usize>(),
            68
        );
        for (i, _) in stones {
            let (x, y) = ((i % r.side) as i32, (i / r.side) as i32);
            for (dx, dy) in [(-1, -1), (0, -1), (-1, 0), (0, 0), (1, 0), (0, 1), (1, 1)] {
                assert_eq!(
                    cells[(y + dy) as usize * r.side + (x + dx) as usize][4] & 1,
                    1
                );
            }
        }
        assert!(on
            .checks
            .iter()
            .any(|check| check.label == "Forêt de départ complète par joueur" && check.passed));
        assert!(on
            .checks
            .iter()
            .any(|check| check.label == "Pierres de départ complètes par joueur" && check.passed));
        assert_eq!(on.map.area(), r.generate().unwrap().map.area());
    }
}

#[test]
fn starting_minerals_fill_only_the_rock_cores_with_global_minerals_off() {
    let geography = Geography::Islands(IslandKind::IndividualSimplex);
    for engine in [EngineMode::Classic, EngineMode::Upgraded] {
        let mut r = request(engine, geography);
        let mut profile = CustomResources::preset(engine);
        profile.minerals.occupancy_percent = 0.0;
        r.custom_resources = Some(profile.clone());
        let off = r.generate().unwrap();
        assert!(off.map.area().chunks_exact(6).all(|c| c[5] < 16));

        let requested = [7, 9, 12, 8, 11];
        let mean = [5, 6, 8, 9, 12];
        profile.start_minerals = StartMineralsProfile {
            enabled: true,
            active: [true; 5],
            shape: MineralZoneShape::Organic,
            allocation: MineralZoneAllocation::Custom,
            core_cells: requested,
            mean,
            ..StartMineralsProfile::preset(engine)
        };
        r.custom_resources = Some(profile);
        let on = r.generate().unwrap();
        let mut counts = [0; 5];
        let mut stock = [0; 5];
        for cell in on.map.area().chunks_exact(6).filter(|c| c[5] >= 16) {
            assert_eq!(cell[1], 32);
            let family = usize::from((cell[5] >> 4) - 1);
            counts[family] += 1;
            stock[family] += usize::from(cell[5] & 15);
        }
        assert_eq!(counts, requested.map(|n| 2 * usize::from(n)));
        assert_eq!(
            stock,
            std::array::from_fn(|i| counts[i] * usize::from(mean[i]))
        );
        assert_eq!(on.map.starts(), off.map.starts());
        assert!(on
            .checks
            .iter()
            .any(|c| c.label == "Zones minérales de départ complètes par joueur" && c.passed));
        assert_eq!(on.map.area(), r.generate().unwrap().map.area());
    }
}
