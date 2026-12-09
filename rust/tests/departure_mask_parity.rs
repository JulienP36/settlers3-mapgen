use mapgen_edm::{
    relief::{DepartureContext, DepartureMask, DepartureNation},
    Map,
};

const EDM: &[u8] = include_bytes!("../../tests/fixtures/imported_goods_r49/1-768-Echappee.edm");
const GAME_MAP: &[u8] = include_bytes!("../../tests/fixtures/imported_map_r50/Wokkel.map");

// FNV-1a over the row-major bit pairs (editor bit 0, game bit 1).
// Oracle: R4 departure_source, editor_start_checks and _native_valid_centers.
const EXPECTED: [[[u64; 5]; 2]; 2] = [
    [
        [
            0x3a11a1204ab3fbf8,
            0xf1da80a864615be6,
            0xf1da80a864615be6,
            0xeda45c3133063208,
            0xf0193afd7e3d9b8c,
        ],
        [
            0xf76a18e4a35b23d0,
            0x3bc9447558ff3cf2,
            0x3bc9447558ff3cf2,
            0x6dcb413c147a25da,
            0xf8bbdb46c6118fd4,
        ],
    ],
    [
        [
            0xbffd7b468b8ced51,
            0xf1838b57739cc935,
            0xfe6ce80a398b424f,
            0x1ed47daeb0d7ed3d,
            0x6805b3cd2db11add,
        ],
        [
            0x8f708d76c5c786cb,
            0x7b850a6e0b7a3d61,
            0x9703d4068da25421,
            0x6a6c0b4640d45e8b,
            0x9002177cf153a041,
        ],
    ],
];

#[test]
fn editor_and_game_admission_match_r4_per_cell() {
    use DepartureContext::{Current, Terrain};
    use DepartureNation::{All, Amazon, Asian, Egyptian, Roman};
    for (bytes, expected) in [EDM, GAME_MAP].into_iter().zip(EXPECTED) {
        let map = Map::from_bytes(bytes).unwrap();
        let original = map.area().to_vec();
        for (context, expected) in [Terrain, Current].into_iter().zip(expected) {
            for (nation, expected) in [All, Roman, Egyptian, Asian, Amazon]
                .into_iter()
                .zip(expected)
            {
                let mask = DepartureMask::from_map(&map, nation, context).unwrap();
                assert!(mask.editor_available);
                assert_eq!(mask.cells.len(), map.side() * map.side());
                let hash = mask
                    .cells
                    .iter()
                    .fold(0xcbf29ce484222325_u64, |hash, cell| {
                        (hash ^ *cell as u64).wrapping_mul(0x100000001b3)
                    });
                assert_eq!(hash, expected, "{} {context:?} {nation:?}", map.side());
            }
        }
        assert_eq!(map.area(), original);
    }
}

#[test]
fn actual_departures_match_r4_independent_of_candidate_filter() {
    use mapgen_edm::relief::placed_start_checks;

    let cases: [(&[u8], &[u8], &[usize], &[usize]); 2] = [
        (
            EDM,
            &[255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 255, 255],
            &[],
            &[0, 9, 10],
        ),
        (GAME_MAP, &[0; 4], &[0], &[]),
    ];
    for (bytes, nations, editor_refused, game_refused) in cases {
        let map = Map::from_bytes(bytes).unwrap();
        assert_eq!(
            map.start_nations(),
            nations.iter().copied().map(Some).collect::<Vec<_>>()
        );
        let starts: Vec<_> = map
            .starts()
            .iter()
            .copied()
            .zip(map.start_nations().iter().copied())
            .enumerate()
            .map(|(slot, (point, nation))| (slot, point, nation))
            .collect();
        let checks = placed_start_checks(&map, &starts).unwrap();
        assert_eq!(checks.len(), nations.len());
        for check in checks {
            assert!(check.editor_spacing);
            assert_eq!(check.editor(), Some(!editor_refused.contains(&check.slot)));
            assert_eq!(check.game_exact, Some(!game_refused.contains(&check.slot)));
        }
        let p = starts[0].1;
        let close = placed_start_checks(&map, &[(0, p, Some(0)), (3, p, Some(0))]).unwrap();
        assert!(close.iter().all(|c| !c.editor_spacing));
        assert_eq!(close[1].slot, 3);
    }
}
