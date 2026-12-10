use mapgen_edm::{
    analysis::{height_percentile, ComponentSelection, MapStats},
    Map,
};

const EDM: &[u8] = include_bytes!("../../tests/fixtures/imported_goods_r49/1-768-Echappee.edm");
const GAME_MAP: &[u8] = include_bytes!("../../tests/fixtures/imported_map_r50/Wokkel.map");

fn analyze(bytes: &[u8]) -> MapStats {
    let map = Map::from_bytes(bytes).unwrap();
    MapStats::from_map(&map, map.starts().iter().copied().enumerate())
}

fn minerals(stats: &MapStats) -> Vec<(usize, usize, usize)> {
    stats
        .minerals
        .iter()
        .map(|m| (m.cells, m.open_stock, m.snow_stock))
        .collect()
}

#[test]
fn editor_map_statistics_match_r4() {
    // Reference values from s3mapgen.application.analysis.core.analyze_map.
    let a = analyze(EDM);
    assert_eq!(a.families.iter().sum::<usize>(), 589_824);
    assert_eq!(a.families[1], 68_961);
    assert_eq!(a.ocean, 151_045);
    assert_eq!(a.lakes.iter().sum::<usize>(), 3864);
    assert_eq!(&a.islands[..5], &[282_839, 42_463, 37_822, 37_006, 34_785]);
    assert_eq!(&a.mountains[..5], &[22_042, 17_975, 3656, 3550, 3488]);
    assert_eq!(&a.rivers[..5], &[165, 81, 78, 75, 65]);
    assert_eq!((a.fish_cells, a.fish_stock), (26_281, 392_892));
    assert_eq!(
        minerals(&a),
        [
            (24_244, 363_660, 0),
            (25_865, 387_975, 0),
            (4149, 62_235, 0),
            (840, 12_600, 0),
            (154, 2310, 0)
        ]
    );
    assert_eq!(height_percentile(&a.heights, 50.0), 27.0);
    assert_eq!(a.players.len(), 12);
    let p = &a.players[0];
    assert_eq!(p.position, (204, 562));
    assert_eq!(p.nearest, Some((47, 4)));
    assert_eq!((p.inner.trees, p.inner.stone, p.inner.fish), (63, 415, 0));
    assert_eq!(
        (p.outer.trees, p.outer.stone, p.outer.fish),
        (86, 827, 7688)
    );
    assert_eq!(p.outer.ore, [14_190, 15_750, 2565, 1425, 0]);
}

#[test]
fn game_map_statistics_match_r4() {
    let a = analyze(GAME_MAP);
    assert_eq!(a.families.iter().sum::<usize>(), 409_600);
    assert_eq!(a.families[1], 31_495);
    assert_eq!(a.ocean, 286_354);
    assert_eq!(a.lakes, [14, 3, 3, 2, 1]);
    assert_eq!(a.islands, [121_457, 1763, 3]);
    assert_eq!(a.mountains, [17_819, 8368, 4456, 852]);
    assert_eq!(&a.rivers[..5], &[71, 40, 22, 19, 17]);
    assert_eq!((a.fish_cells, a.fish_stock), (33_808, 270_464));
    assert_eq!(
        minerals(&a),
        [
            (7325, 58_600, 0),
            (4212, 33_696, 0),
            (455, 3640, 0),
            (0, 0, 0),
            (0, 0, 0)
        ]
    );
    assert_eq!(height_percentile(&a.heights, 90.0), 88.0);
    assert_eq!(a.players.len(), 4);
    let p = &a.players[0];
    assert_eq!(p.nearest, Some((120, 2)));
    assert_eq!(
        (p.inner.trees, p.inner.stone, p.inner.fish),
        (145, 84, 7040)
    );
    assert_eq!(
        (p.outer.trees, p.outer.stone, p.outer.fish),
        (93, 1644, 65_248)
    );
    assert_eq!(p.outer.ore, [1904, 0, 496, 0, 0]);
}

#[test]
fn ranked_components_match_their_cells_even_when_sizes_are_equal() {
    use ComponentSelection::{AllLakes, Island, Lake, Mountain, Ocean, River};
    let a = analyze(GAME_MAP);
    let cell_count = a.families.iter().sum::<usize>();
    let stats = &a;
    let selected =
        |selection| (0..cell_count).filter(move |&i| stats.component_contains(selection, i));
    for (ranks, selection) in [
        (&a.islands, Island as fn(usize) -> ComponentSelection),
        (&a.mountains, Mountain),
        (&a.lakes, Lake),
        (&a.rivers, River),
    ] {
        for (rank, count) in ranks.iter().copied().enumerate() {
            assert_eq!(selected(selection(rank)).count(), count);
        }
    }
    let first_tie: Vec<_> = selected(Lake(1)).collect();
    let second_tie: Vec<_> = selected(Lake(2)).collect();
    assert_eq!(first_tie.len(), second_tie.len());
    assert!(first_tie[0] < second_tie[0]);
    assert!(first_tie.iter().all(|i| !second_tie.contains(i)));
    assert_eq!(selected(Ocean).count(), a.ocean);
    assert_eq!(selected(AllLakes).count(), a.lakes.iter().sum());
    assert_eq!(
        a.families[7],
        selected(Ocean).count() + selected(AllLakes).count()
    );
}
