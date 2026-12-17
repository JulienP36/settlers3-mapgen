use mapgen_edm::relief::{
    CustomResources, DepartureMode, EngineMode, Geography, IslandKind, MapRequest, MirrorMode,
    PlayerOptions,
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
