use std::{
    io::{self, Read, Write},
    sync::Arc,
};

use eframe::egui::Context;
use mapgen_edm::{
    export::{ExportFormat, ExportGoods, ExportSlot},
    Map,
};

use crate::{GeneratedData, GenerationCheck, MapImage};

pub const THUMB_SIDE: usize = 56;
pub const THUMB_BYTES: usize = THUMB_SIDE * THUMB_SIDE * 3;
const MAGIC: &[u8] = b"S3MAPSESSION\x01";

#[derive(Clone)]
pub enum Snapshot {
    Imported(ExportFormat, Arc<[u8]>),
    Generated(Arc<Map>, GeneratedData),
}

impl Snapshot {
    pub fn from_image(image: &MapImage) -> Option<Self> {
        if let Some((format, bytes)) = &image.imported {
            return Some(Self::Imported(*format, Arc::clone(bytes)));
        }
        image
            .generated
            .clone()
            .map(|meta| Self::Generated(Arc::clone(&image.map), meta))
    }

    pub fn map(&self) -> Result<Arc<Map>, String> {
        match self {
            Self::Imported(_, bytes) => Map::from_bytes(bytes)
                .map(Arc::new)
                .map_err(|e| e.to_string()),
            Self::Generated(map, _) => Ok(Arc::clone(map)),
        }
    }

    pub fn restore(&self, ctx: &Context, name: String) -> Result<MapImage, String> {
        match self {
            Self::Imported(format, bytes) => MapImage::load(ctx, Arc::clone(bytes), name, *format),
            Self::Generated(map, data) => {
                MapImage::new_shared(ctx, Arc::clone(map), name, Some(data.clone()))
            }
        }
    }

    pub fn starts(&self, map: &Map) -> Vec<(usize, (u32, u32))> {
        match self {
            Self::Imported(..) => map.starts().iter().copied().enumerate().collect(),
            Self::Generated(_, data) => data
                .slots
                .iter()
                .enumerate()
                .filter_map(|(i, slot)| slot.position.map(|p| (i, p)))
                .collect(),
        }
    }

    pub fn write(&self, mut out: impl Write, preview: &[u8]) -> io::Result<()> {
        if preview.len() != THUMB_BYTES {
            return Err(invalid());
        }
        out.write_all(MAGIC)?;
        match self {
            Self::Imported(format, bytes) => {
                let tag = if *format == ExportFormat::Edm { 0 } else { 1 };
                out.write_all(&[tag])?;
                put(&mut out, bytes.len().try_into().map_err(|_| invalid())?)?;
                out.write_all(bytes)?;
            }
            Self::Generated(map, meta) => {
                out.write_all(&[2, meta.goods as u8])?;
                put(&mut out, map.version())?;
                put(&mut out, map.side() as u32)?;
                put(&mut out, meta.slots.len() as u32)?;
                for slot in &meta.slots {
                    let (x, y) = slot.position.unwrap_or((u32::MAX, u32::MAX));
                    put(&mut out, x)?;
                    put(&mut out, y)?;
                    out.write_all(&[slot.nation, slot.team])?;
                }
                put(&mut out, meta.checks.len() as u32)?;
                for check in &meta.checks {
                    let label = check.label.as_bytes();
                    put(&mut out, label.len() as u32)?;
                    out.write_all(label)?;
                    out.write_all(&[u8::from(check.passed)])?;
                }
                out.write_all(map.area())?;
            }
        }
        out.write_all(preview)
    }

    pub fn read(mut input: impl Read, len: u64) -> io::Result<Self> {
        let mut header = [0; MAGIC.len()];
        input.read_exact(&mut header)?;
        if header != MAGIC {
            return Err(io::Error::other("Format d’archive de carte incompatible."));
        }
        let snapshot = match get::<1>(&mut input)?[0] {
            tag @ (0 | 1) => {
                let count = get_u32(&mut input)? as usize;
                if count as u64 + (MAGIC.len() + 5 + THUMB_BYTES) as u64 != len {
                    return Err(invalid());
                }
                Self::Imported(
                    if tag == 0 {
                        ExportFormat::Edm
                    } else {
                        ExportFormat::Map
                    },
                    bytes(&mut input, count)?.into(),
                )
            }
            2 => {
                let goods = match get::<1>(&mut input)?[0] {
                    2 => ExportGoods::Medium,
                    3 => ExportGoods::High,
                    _ => return Err(invalid()),
                };
                let version = get_u32(&mut input)?;
                let side = get_u32(&mut input)? as usize;
                let slots = get_u32(&mut input)?;
                if !mapgen_edm::export::supports_size(side) || slots > 20 {
                    return Err(invalid());
                }
                let mut data = GeneratedData {
                    goods,
                    slots: Vec::new(),
                    checks: Vec::new(),
                };
                for _ in 0..slots {
                    let x = get_u32(&mut input)?;
                    let y = get_u32(&mut input)?;
                    let [nation, team] = get(&mut input)?;
                    let position = if x == u32::MAX && y == u32::MAX {
                        None
                    } else if x < side as u32 && y < side as u32 && matches!(nation, 0..=3 | 255) {
                        Some((x, y))
                    } else {
                        return Err(invalid());
                    };
                    data.slots.push(ExportSlot {
                        position,
                        nation,
                        team,
                    });
                }
                let checks = get_u32(&mut input)?;
                if checks > 256 {
                    return Err(invalid());
                }
                for _ in 0..checks {
                    let count = get_u32(&mut input)? as usize;
                    if count > 512 {
                        return Err(invalid());
                    }
                    let label =
                        String::from_utf8(bytes(&mut input, count)?).map_err(|_| invalid())?;
                    data.checks.push(GenerationCheck {
                        label,
                        passed: get::<1>(&mut input)?[0] == 1,
                    });
                }
                let area = bytes(&mut input, side * side * 6)?;
                let players = data
                    .slots
                    .iter()
                    .filter_map(|s| s.position.map(|p| (p, s.nation)));
                let map =
                    Map::from_session_area(version, side, area, players).map_err(|_| invalid())?;
                Self::Generated(Arc::new(map), data)
            }
            _ => return Err(invalid()),
        };
        let _ = get::<THUMB_BYTES>(&mut input)?;
        if input.read(&mut [0])? > 0 {
            return Err(invalid());
        }
        Ok(snapshot)
    }
}

fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "Archive de carte incomplète ou illisible.",
    )
}
fn put(out: &mut impl Write, value: u32) -> io::Result<()> {
    out.write_all(&value.to_le_bytes())
}
fn get<const N: usize>(input: &mut impl Read) -> io::Result<[u8; N]> {
    let mut buffer = [0; N];
    input.read_exact(&mut buffer)?;
    Ok(buffer)
}
fn get_u32(input: &mut impl Read) -> io::Result<u32> {
    Ok(u32::from_le_bytes(get(input)?))
}
fn bytes(input: &mut impl Read, len: usize) -> io::Result<Vec<u8>> {
    let mut buffer = vec![0; len];
    input.read_exact(&mut buffer)?;
    Ok(buffer)
}

pub fn thumbnail(rgb: &[u8], side: usize) -> Vec<u8> {
    (0..THUMB_SIDE * THUMB_SIDE)
        .flat_map(|i| {
            let y = (2 * (i / THUMB_SIDE) + 1) * side / (2 * THUMB_SIDE);
            let x = (2 * (i % THUMB_SIDE) + 1) * side / (2 * THUMB_SIDE);
            rgb[3 * (y * side + x)..3 * (y * side + x) + 3]
                .iter()
                .copied()
        })
        .collect()
}
