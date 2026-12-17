use mapgen_edm::{
    export::{encode, reexport, ExportError, ExportFormat::*, ExportGoods, ExportPlayers::*},
    relief::{
        DepartureMode, EngineMode, Geography, IslandKind, MapRequest, MirrorMode, PlayerOptions,
    },
    Map,
};

const ECHAPPEE: &[u8] =
    include_bytes!("../../tests/fixtures/imported_goods_r49/1-768-Echappee.edm");
const WOKKEL: &[u8] = include_bytes!("../../tests/fixtures/imported_map_r50/Wokkel.map");

#[test]
fn same_format_preserves_every_byte_of_the_source() {
    for (bytes, format) in [(ECHAPPEE, Edm), (WOKKEL, Map)] {
        assert_eq!(reexport(bytes, format, format, All).unwrap(), bytes);
    }
}

#[test]
fn conversion_preserves_real_player_setups_and_scenario_objects() {
    for (source, original, destination) in [(ECHAPPEE, Edm, Map), (WOKKEL, Map, Edm)] {
        let output = reexport(source, original, destination, All).unwrap();
        let original_map = Map::from_bytes(source).unwrap();
        let exported_map = Map::from_bytes(&output).unwrap();
        assert_eq!(original_map.side(), exported_map.side());
        assert_eq!(original_map.starts(), exported_map.starts());
        assert_eq!(original_map.start_nations(), exported_map.start_nations());
        assert_eq!(
            payload(source, 1).unwrap()[4..12],
            payload(&output, 1).unwrap()[4..12]
        );
        for kind in [2, 3, 7, 8, 9] {
            assert_eq!(payload(source, kind), payload(&output, kind), "part {kind}");
        }
        assert_eq!(payload(&output, 4).is_some(), destination == Map);
        assert_checksum(&output);
    }
}

#[test]
fn generated_team_islands_survive_two_reopens_and_idle_edm_has_no_map_export() {
    let request = MapRequest {
        engine: EngineMode::Upgraded,
        custom_resources: None,
        geography: Geography::Islands(IslandKind::Teams),
        departure: DepartureMode::Teams,
        mirror: MirrorMode::None,
        side: 512,
        seed: 2026100817,
        players: vec![
            PlayerOptions { nation: 0, team: 1 },
            PlayerOptions { nation: 1, team: 1 },
            PlayerOptions { nation: 2, team: 2 },
            PlayerOptions { nation: 3, team: 2 },
        ],
        random_team_count: 2,
    };
    let generated = request.generate().unwrap();
    assert!(generated.slots.iter().all(|slot| slot.position.is_some()));
    let edm = encode(&generated.map, &generated.slots, Edm, All, generated.goods).unwrap();
    let map_file = reexport(&edm, Edm, Map, All).unwrap();
    let edm_again = reexport(&map_file, Map, Edm, All).unwrap();
    let read = Map::from_bytes(&edm_again).unwrap();
    assert_eq!(read.starts(), generated.map.starts());
    assert_eq!(read.start_nations(), generated.map.start_nations());
    assert_eq!(
        &payload(&edm_again, 3).unwrap()[33..],
        &[0, 0, 0, 0, 1, 0, 1, 0]
    );
    assert_eq!(read.version(), 11);
    assert_checksum(&map_file);
    assert_checksum(&edm_again);

    let empty = encode(&generated.map, &[], Edm, Empty, ExportGoods::Medium).unwrap();
    assert!(matches!(
        reexport(&empty, Edm, Map, All),
        Err(ExportError::NoStarts)
    ));
    let emptied = reexport(&map_file, Map, Edm, Empty).unwrap();
    assert!(Map::from_bytes(&emptied).unwrap().starts().is_empty());
    assert_eq!(payload(&emptied, 3).unwrap().len(), 33);
    assert_checksum(&emptied);
}

fn word(bytes: &[u8]) -> u32 {
    u32::from_le_bytes(bytes.try_into().unwrap())
}

fn payload(mut bytes: &[u8], wanted: u32) -> Option<Vec<u8>> {
    bytes = &bytes[8..];
    while let Some(header) = bytes.get(..8) {
        let kind = word(&header[..4]);
        let length = word(&header[4..]) as usize;
        if kind == wanted {
            let mut key = kind as u8;
            return Some(
                bytes[8..length]
                    .iter()
                    .map(|b| {
                        let plain = b ^ key;
                        key = (key << 1) ^ plain;
                        plain
                    })
                    .collect(),
            );
        }
        bytes = &bytes[length..];
    }
    None
}

fn assert_checksum(bytes: &[u8]) {
    assert_eq!(bytes.len() % 4, 0);
    let sum = bytes[8..]
        .chunks_exact(4)
        .fold(0_u32, |acc, chunk| (acc >> 31) | ((acc << 1) ^ word(chunk)));
    assert_eq!(word(&bytes[..4]), sum);
}
