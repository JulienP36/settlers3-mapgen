use mapgen_edm::relief::{
    CustomResources, DepartureMode, EngineMode, Geography, IslandKind, MapRequest, MirrorMode,
    PlayerOptions, RiverAlgorithm, RiverProfile, TerrainFamily,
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
