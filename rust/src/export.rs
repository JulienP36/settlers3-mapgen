//! EDM/MAP output through the verified R4 scaffolds.

use crate::{decrypt, read_u32, Map, CELL_BYTES, HEADER_BYTES, PLAYER_BYTES};
use std::fmt;

const EDM: &[u8] = include_bytes!("../../data/scaffold_768.edm");
const MAP: &[u8] = include_bytes!("../../data/scaffold_768.map");

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Edm,
    Map,
}

impl ExportFormat {
    pub fn from_extension(extension: &str) -> Option<Self> {
        if extension.eq_ignore_ascii_case("edm") {
            Some(Self::Edm)
        } else if extension.eq_ignore_ascii_case("map") {
            Some(Self::Map)
        } else {
            None
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Edm => "edm",
            Self::Map => "map",
        }
    }
}

pub fn supports_size(side: usize) -> bool {
    (256..=768).contains(&side) && side % 64 == 0
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ExportPlayers {
    #[default]
    All,
    Placed,
    Empty,
}

#[derive(Clone, Copy)]
#[repr(u32)]
pub enum ExportGoods {
    Medium = 2,
    High = 3,
}

#[derive(Debug)]
pub enum ExportError {
    Incomplete,
    TestRequiresEdm,
    InvalidMap,
    InvalidScaffold,
    HeightCorrection,
    NoStarts,
    InvalidSourcePlayers,
}

impl fmt::Display for ExportError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::Incomplete => "Des joueurs sont sans départ. Utiliser un EDM de test.",
            Self::TestRequiresEdm => "L’export de test est réservé aux EDM.",
            Self::InvalidMap => "Grille ou données joueurs invalides.",
            Self::InvalidScaffold => "Structure du modèle EDM/MAP invalide.",
            Self::NoStarts => "Aucun départ disponible pour un MAP. Utiliser un EDM.",
            Self::InvalidSourcePlayers => {
                "Le fichier ne contient pas les données joueurs attendues pour une conversion."
            }
            Self::HeightCorrection => "La correction des hauteurs de l’éditeur ne converge pas.",
        })
    }
}

impl std::error::Error for ExportError {}

/// Slot parameters captured when the displayed map was generated.
#[derive(Clone, Copy)]
pub struct ExportSlot {
    pub position: Option<(u32, u32)>,
    pub nation: u8,
    pub team: u8,
}

pub fn encode(
    map: &Map,
    slots: &[ExportSlot],
    format: ExportFormat,
    players: ExportPlayers,
    goods: ExportGoods,
) -> Result<Vec<u8>, ExportError> {
    let side = map.side();
    if !supports_size(side) || slots.len() > 20 {
        return Err(ExportError::InvalidMap);
    }
    if format == ExportFormat::Map && players != ExportPlayers::All {
        return Err(ExportError::TestRequiresEdm);
    }
    if players == ExportPlayers::All && slots.iter().any(|slot| slot.position.is_none()) {
        return Err(ExportError::Incomplete);
    }
    let players: Vec<_> = if players == ExportPlayers::Empty {
        Vec::new()
    } else {
        slots
            .iter()
            .filter_map(|slot| slot.position.map(|point| (point, slot.nation, slot.team)))
            .collect()
    };
    if players.iter().any(|&((x, y), nation, team)| {
        x as usize >= side || y as usize >= side || !matches!(nation, 0..=3 | 255) || team > 20
    }) {
        return Err(ExportError::InvalidMap);
    }
    let count = players.len();
    let mut records = vec![0; count * PLAYER_BYTES];
    let mut alliances = [None; 21];
    let mut next = 0;
    let mut teams = Vec::with_capacity(count * 2);
    let mut version = 0;
    for (record, &((x, y), nation, team)) in records.chunks_exact_mut(PLAYER_BYTES).zip(&players) {
        record[..4].copy_from_slice(&u32::from(nation).to_le_bytes());
        record[4..8].copy_from_slice(&x.to_le_bytes());
        record[8..12].copy_from_slice(&y.to_le_bytes());
        if nation == 3 {
            version = 11;
        }
        let mut allocation = || {
            let id = next;
            next += 1;
            id
        };
        let encoded = if team == 0 {
            allocation()
        } else {
            *alliances[usize::from(team)].get_or_insert_with(allocation)
        };
        teams.extend([encoded, 0]);
    }
    write_scaffold(
        map,
        format,
        PlayerParts {
            count,
            goods: goods as u32,
            records,
            setup: Setup::Teams(teams),
            version,
        },
        &[],
    )
}

/// Save an opened map. With all players and the original format, copy the file
/// verbatim. Conversion uses the destination scaffold and the source's known
/// player/setup and preplaced-entity parts.
pub fn reexport(
    source: &[u8],
    original: ExportFormat,
    format: ExportFormat,
    players: ExportPlayers,
) -> Result<Vec<u8>, ExportError> {
    let map = Map::from_bytes(source).map_err(|_| ExportError::InvalidMap)?;
    if !supports_size(map.side()) || map.starts().len() > 20 {
        return Err(ExportError::InvalidMap);
    }
    if format == ExportFormat::Map && players != ExportPlayers::All {
        return Err(ExportError::TestRequiresEdm);
    }
    if format == ExportFormat::Map && map.starts().is_empty() {
        return Err(ExportError::NoStarts);
    }
    if format == original && players != ExportPlayers::Empty {
        return Ok(source.to_vec());
    }
    if players == ExportPlayers::Empty {
        return encode(&map, &[], format, players, ExportGoods::Medium);
    }

    let (info, records, setup, objects) = source_parts(source)?;
    let count = map.starts().len();
    if read_u32(&info[4..8]) as usize != count
        || records.len() != count * PLAYER_BYTES
        || setup.is_empty()
        || setup.len() % (33 + count * 2) != 0
        || map
            .starts()
            .iter()
            .zip(map.start_nations())
            .any(|(&(x, y), nation)| {
                x as usize >= map.side() || y as usize >= map.side() || nation.is_none()
            })
    {
        return Err(ExportError::InvalidSourcePlayers);
    }
    let version = if map.start_nations().contains(&Some(3)) {
        map.version().max(11)
    } else {
        map.version()
    };
    write_scaffold(
        &map,
        format,
        PlayerParts {
            count,
            goods: read_u32(&info[8..12]),
            records,
            setup: Setup::Source(setup),
            version,
        },
        &objects,
    )
}

type SourceParts<'a> = (Vec<u8>, Vec<u8>, Vec<u8>, Vec<&'a [u8]>);

fn source_parts(source: &[u8]) -> Result<SourceParts<'_>, ExportError> {
    // Map::from_bytes has already validated each part's bounds.
    let mut metadata = [None, None, None];
    let mut objects = Vec::new();
    let mut offset = HEADER_BYTES;
    let mut terminal = false;
    while let Some(header) = source[offset..].get(..HEADER_BYTES) {
        let kind = read_u32(&header[..4]);
        let length = read_u32(&header[4..8]) as usize;
        let part = &source[offset..offset + length];
        offset += length;
        match kind {
            0 if length == HEADER_BYTES => {
                terminal = true;
                break;
            }
            1..=3 => {
                let entry = &mut metadata[kind as usize - 1];
                if entry.is_some() {
                    return Err(ExportError::InvalidSourcePlayers);
                }
                *entry = Some(decrypt(&part[HEADER_BYTES..], kind as u8));
            }
            7..=9 => objects.push(part),
            _ => {}
        }
    }
    match metadata {
        [Some(info), Some(records), Some(setup)] if terminal && info.len() >= 12 => {
            Ok((info, records, setup, objects))
        }
        _ => Err(ExportError::InvalidSourcePlayers),
    }
}

enum Setup {
    Teams(Vec<u8>),
    Source(Vec<u8>),
}

struct PlayerParts {
    count: usize,
    goods: u32,
    records: Vec<u8>,
    setup: Setup,
    version: u32,
}

fn write_scaffold(
    map: &Map,
    format: ExportFormat,
    player_parts: PlayerParts,
    objects: &[&[u8]],
) -> Result<Vec<u8>, ExportError> {
    let PlayerParts {
        count,
        goods,
        records,
        setup,
        version: minimum_version,
    } = player_parts;
    let mut records = Some(records);
    let mut setup = Some(setup);
    let side = map.side();
    let mut area = map.area().to_vec();
    prepare_editor(&mut area, side)?;
    let template = match format {
        ExportFormat::Edm => EDM,
        ExportFormat::Map => MAP,
    };
    let mut version = read_u32(&template[4..8]).max(minimum_version);
    let mut output = vec![0; HEADER_BYTES];
    let mut seen = [false; 7];
    let mut offset = HEADER_BYTES;
    let mut terminal = false;
    while let Some(header) = template[offset..].get(..HEADER_BYTES) {
        let kind = read_u32(&header[..4]);
        let length = read_u32(&header[4..8]) as usize;
        if length < HEADER_BYTES || length > template.len() - offset {
            return Err(ExportError::InvalidScaffold);
        }
        let whole_part = &template[offset..offset + length];
        let payload = &whole_part[HEADER_BYTES..];
        offset += length;
        let mut replacement = None;
        match kind {
            1 if !seen[1] && payload.len() >= 24 => {
                let mut info = decrypt(&payload[..24], 1);
                info[4..8].copy_from_slice(&(count as u32).to_le_bytes());
                info[8..12].copy_from_slice(&goods.to_le_bytes());
                replacement = Some(info);
                seen[1] = true;
            }
            2 if !seen[2] => {
                replacement = records.take();
                seen[2] = true;
            }
            3 if !seen[3] && payload.len() >= 33 => {
                replacement = setup.take().map(|setup| match setup {
                    Setup::Source(bytes) => bytes,
                    Setup::Teams(teams) => {
                        let mut header = decrypt(&payload[..33], 3);
                        header.extend(teams);
                        header
                    }
                });
                seen[3] = true;
            }
            4 => replacement = Some(minimap(&area, side)),
            6 if !seen[6] && crate::read_area(payload).is_some() => {
                let mut encoded = (side as u32).to_le_bytes().to_vec();
                encoded.extend_from_slice(&area);
                replacement = Some(encoded);
                seen[6] = true;
            }
            7..=9 if !objects.is_empty() => continue,
            9 => version = version_for_goods(version, payload),
            0 if length == HEADER_BYTES => {
                for part in objects {
                    if read_u32(&part[..4]) == 9 {
                        version = version_for_goods(version, &part[HEADER_BYTES..]);
                    }
                    output.extend_from_slice(part);
                }
            }
            _ => {}
        }
        if let Some(replacement) = replacement {
            output.extend_from_slice(&kind.to_le_bytes());
            output.extend_from_slice(&((replacement.len() + HEADER_BYTES) as u32).to_le_bytes());
            let mut key = kind as u8;
            output.extend(replacement.into_iter().map(|byte| {
                let encoded = byte ^ key;
                key = (key << 1) ^ byte;
                encoded
            }));
        } else {
            output.extend_from_slice(whole_part);
        }
        terminal = kind == 0 && length == HEADER_BYTES;
    }
    if !terminal || ![1, 2, 3, 6].into_iter().all(|i| seen[i]) {
        return Err(ExportError::InvalidScaffold);
    }
    let remainder = output.len() % 4;
    if remainder != 0 {
        output.extend_from_slice(&(remainder as u32).to_le_bytes()[..4 - remainder]);
    }
    output[4..8].copy_from_slice(&version.to_le_bytes());
    let checksum = output[8..].chunks_exact(4).fold(0_u32, |acc, word| {
        (acc >> 31) | ((acc << 1) ^ read_u32(word))
    });
    output[..4].copy_from_slice(&checksum.to_le_bytes());
    Ok(output)
}

fn version_for_goods(version: u32, payload: &[u8]) -> u32 {
    if payload.len() < 4 {
        return version;
    }
    let goods = decrypt(payload, 9);
    if 8_u64 * u64::from(read_u32(&goods[..4])) + 4 == goods.len() as u64
        && goods[4..].chunks_exact(8).any(|record| record[4] > 33)
    {
        version.max(11)
    } else {
        version
    }
}

fn minimap(area: &[u8], side: usize) -> Vec<u8> {
    const SIZE: usize = 256;
    let mut bytes = (SIZE as u32).to_le_bytes().to_vec();
    bytes.reserve(SIZE * SIZE * 2);
    for row in 0..SIZE {
        let y = (2 * row + 1) * side / (2 * SIZE);
        for col in 0..SIZE {
            let x = (2 * col + 1) * side / (2 * SIZE);
            let i = (y * side + x) * CELL_BYTES;
            let [r, g, b] = crate::preview::color(area[i + 1], area[i + 2]);
            let pixel = u16::from(r >> 3) << 10 | u16::from(g >> 3) << 5 | u16::from(b >> 3);
            bytes.extend_from_slice(&pixel.to_le_bytes());
        }
    }
    bytes
}

pub(crate) fn prepare_editor(area: &mut [u8], side: usize) -> Result<(), ExportError> {
    for y in 1..side - 1 {
        for x in 1..side - 1 {
            let cell = y * side + x;
            let i = cell * CELL_BYTES;
            match area[i + 1] {
                48 if [
                    cell - side - 1,
                    cell - side,
                    cell - 1,
                    cell + 1,
                    cell + side,
                    cell + side + 1,
                ]
                .into_iter()
                .any(|neighbor| area[neighbor * CELL_BYTES + 1] == 0) =>
                {
                    area[i + 1] = 250;
                    area[i + 4] |= 1;
                    area[i] = 0;
                }
                48 => {
                    area[i + 4] &= 254;
                    area[i] = area[i].max(1);
                }
                80 | 81 => area[i + 4] &= 254,
                _ => {}
            }
        }
    }

    let mut height: Vec<i32> = area
        .chunks_exact(CELL_BYTES)
        .map(|cell| {
            if cell[1] <= 7 || cell[1] == 250 {
                0
            } else {
                i32::from(cell[0].max(1))
            }
        })
        .collect();
    for _ in 0..1024 {
        let mut changed = false;
        for y in 0..side {
            for x in 0..side {
                let i = y * side + x;
                let center = height[i];
                let (north_a, north_b) = if y > 0 {
                    (height[i - side], height[i - side - usize::from(x > 0)])
                } else {
                    (center, center)
                };
                let (south_a, south_b) = if y + 1 < side {
                    (
                        height[i + side],
                        height[i + side + usize::from(x + 1 < side)],
                    )
                } else {
                    (center, center)
                };
                let north_min = if y > 0 {
                    north_a.min(north_b).min(225)
                } else {
                    center
                };
                let south_min = if y + 1 < side {
                    south_a.min(south_b).min(225)
                } else {
                    center
                };
                let lower =
                    (center - north_a.max(north_b) + 7).min(center - south_a.max(south_b) + 5);
                let upper = (north_min - center + 5).min(south_min - center + 7);
                if upper < 0 || lower < 0 {
                    if (upper + lower >= 0 && upper < 0) || (upper + lower < 0 && upper < lower) {
                        height[i] = (center + upper.min(0)).max(0);
                    }
                    changed = true;
                }
            }
        }
        if !changed {
            for (cell, height) in area.chunks_exact_mut(CELL_BYTES).zip(height) {
                cell[0] = height as u8;
                match cell[1] {
                    80 | 81 => cell[4] |= 1,
                    250 => {
                        cell[1] = 48;
                        cell[4] &= 254;
                    }
                    _ => {}
                }
            }
            return Ok(());
        }
    }
    Err(ExportError::HeightCorrection)
}
