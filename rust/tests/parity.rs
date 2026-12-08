use mapgen_edm::{Map, ReadError};

const EDM: &[u8] = include_bytes!("../../tests/fixtures/imported_goods_r49/1-768-Echappee.edm");
const GAME_MAP: &[u8] = include_bytes!("../../tests/fixtures/imported_map_r50/Wokkel.map");

#[test]
fn editor_map_keeps_native_cell_coordinates_and_player_order() {
    let map = Map::from_bytes(EDM).unwrap();
    assert_eq!(map.side(), 768);
    assert_eq!(map.area().len(), 768 * 768 * 6);
    assert_eq!(
        map.starts(),
        &[
            (204, 562),
            (538, 173),
            (659, 280),
            (416, 113),
            (321, 641),
            (84, 420),
            (250, 283),
            (482, 511),
            (280, 456),
            (497, 268),
            (546, 463),
            (307, 246),
        ]
    );
    assert_eq!(map.cell(100, 300), Some(&[25, 16, 0, 255, 0, 0]));
    assert_eq!(map.cell(300, 100), Some(&[0, 7, 0, 255, 1, 0]));
    assert_eq!(map.cell(768, 0), None);
    assert_eq!(map.cell(0, 768), None);

    let rgb = map.global_rgb();
    assert_eq!(rgb.len(), 768 * 768 * 3);
    let grass = (300 * 768 + 100) * 3;
    let deep_water = (100 * 768 + 300) * 3;
    assert_eq!(rgb[grass..grass + 3], [72, 148, 69]);
    assert_eq!(rgb[deep_water..deep_water + 3], [17, 69, 143]);
}

#[test]
fn game_map_keeps_player_order() {
    let map = Map::from_bytes(GAME_MAP).unwrap();
    assert_eq!(map.side(), 640);
    assert_eq!(
        map.starts(),
        &[(320, 320), (536, 300), (510, 450), (178, 402)]
    );
}

#[test]
fn rejects_truncated_header_and_parts() {
    assert_eq!(Map::from_bytes(&[0; 7]), Err(ReadError::ShortHeader));
    for length in [0_u32, 7, 9, u32::MAX] {
        let mut bytes = vec![0; 12];
        bytes.extend(length.to_le_bytes());
        assert_eq!(
            Map::from_bytes(&bytes),
            Err(ReadError::InvalidPart { offset: 8 })
        );
    }
}

#[test]
fn permits_only_aligned_tail_after_empty_terminal() {
    for padding in 1..=3 {
        let mut bytes = vec![0; 8];
        add_part(&mut bytes, 6, &[1, 0, 0, 0, 123, 16, 0, 255, 0, 0]);
        add_part(&mut bytes, 17, &vec![0; (6 - padding) % 4]);
        let before_terminal = bytes.len();
        add_part(&mut bytes, 0, &[]);
        let tail_offset = bytes.len();
        bytes.extend(vec![0xa7; padding]);
        assert_eq!(Map::from_bytes(&bytes).unwrap().side(), 1);
        assert_eq!(
            Map::from_bytes(&bytes[..bytes.len() - 1]),
            if padding == 1 {
                Map::from_bytes(&bytes[..tail_offset])
            } else {
                Err(ReadError::UnexpectedTail {
                    offset: tail_offset,
                })
            }
        );
        bytes.drain(before_terminal..tail_offset);
        assert_eq!(
            Map::from_bytes(&bytes),
            Err(ReadError::UnexpectedTail {
                offset: before_terminal
            })
        );
    }
}

#[test]
fn ignores_incompatible_area_parts_but_checks_the_entire_file() {
    let mut bytes = vec![0; 8];
    add_part(&mut bytes, 6, &u32::MAX.to_le_bytes());
    assert_eq!(Map::from_bytes(&bytes), Err(ReadError::MissingArea));

    add_part(&mut bytes, 6, &[1, 0, 0, 0, 123, 16, 0, 255, 0, 0]);
    assert_eq!(
        Map::from_bytes(&bytes).unwrap().cell(0, 0),
        Some(&[123, 16, 0, 255, 0, 0])
    );

    let offset = bytes.len();
    bytes.extend([0; 8]);
    assert_eq!(
        Map::from_bytes(&bytes),
        Err(ReadError::InvalidPart { offset })
    );
}

fn add_part(bytes: &mut Vec<u8>, kind: u32, payload: &[u8]) {
    bytes.extend(kind.to_le_bytes());
    bytes.extend((8 + payload.len() as u32).to_le_bytes());
    let mut key = kind as u8;
    for &decoded in payload {
        bytes.push(decoded ^ key);
        key = (key << 1) ^ decoded;
    }
}
