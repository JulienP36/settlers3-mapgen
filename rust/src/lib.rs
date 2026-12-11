//! EDM/MAP grid, player starts and static preview.

pub mod analysis;
pub mod export;
mod preview;
pub mod relief;

use std::fmt;

const HEADER_BYTES: usize = 8;
const CELL_BYTES: usize = 6;
const PLAYER_BYTES: usize = 45;

#[derive(Debug, PartialEq, Eq)]
pub enum ReadError {
    ShortHeader,
    InvalidPart { offset: usize },
    UnexpectedTail { offset: usize },
    MissingArea,
}

impl fmt::Display for ReadError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ShortHeader => write!(out, "Truncated EDM/MAP header"),
            Self::InvalidPart { offset } => write!(out, "Invalid part at byte {offset}"),
            Self::UnexpectedTail { offset } => write!(out, "Unexpected bytes at byte {offset}"),
            Self::MissingArea => write!(out, "Compatible Area part not found"),
        }
    }
}

impl std::error::Error for ReadError {}

#[derive(Debug, PartialEq, Eq)]
pub struct Map {
    version: u32,
    side: usize,
    area: Vec<u8>,
    starts: Vec<(u32, u32)>,
    start_nations: Vec<Option<u8>>,
}

impl Map {
    /// Rebuild a previously generated map from the viewer's lossless session snapshot.
    pub fn from_session_area(
        version: u32,
        side: usize,
        area: Vec<u8>,
        players: impl IntoIterator<Item = ((u32, u32), u8)>,
    ) -> Result<Self, ReadError> {
        if !export::supports_size(side) || area.len() != side * side * CELL_BYTES {
            return Err(ReadError::MissingArea);
        }
        let (starts, start_nations) = players
            .into_iter()
            .map(|(position, nation)| (position, Some(nation)))
            .unzip();
        Ok(Self {
            version,
            side,
            area,
            starts,
            start_nations,
        })
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, ReadError> {
        if bytes.len() < HEADER_BYTES {
            return Err(ReadError::ShortHeader);
        }
        let version = read_u32(&bytes[4..8]);
        let mut area = None;
        let mut players = None;
        let mut offset = HEADER_BYTES;
        let mut terminal = false;

        while let Some(header) = bytes[offset..].get(..HEADER_BYTES) {
            let kind = read_u32(&header[..4]);
            let length = read_u32(&header[4..8]) as usize;
            if length < HEADER_BYTES || length > bytes.len() - offset {
                return Err(ReadError::InvalidPart { offset });
            }
            let payload = &bytes[offset + HEADER_BYTES..offset + length];
            match kind {
                6 if area.is_none() => area = read_area(payload),
                2 if players.is_none()
                    && payload.len() >= PLAYER_BYTES
                    && payload.len() % PLAYER_BYTES == 0 =>
                {
                    players = Some(
                        decrypt(payload, 2)
                            .chunks_exact(PLAYER_BYTES)
                            .map(|record| {
                                let nation = read_u32(&record[..4]);
                                let position = (read_u32(&record[4..8]), read_u32(&record[8..12]));
                                (
                                    position,
                                    matches!(nation, 0..=3 | 255).then_some(nation as u8),
                                )
                            })
                            .unzip(),
                    );
                }
                _ => {}
            }
            terminal = kind == 0 && length == HEADER_BYTES;
            offset += length;
        }

        // Some editor files use opaque padding after the empty terminal part.
        let tail = bytes.len() - offset;
        if tail != 0 && !(terminal && tail <= 3 && bytes.len() % 4 == 0) {
            return Err(ReadError::UnexpectedTail { offset });
        }

        let (side, area) = area.ok_or(ReadError::MissingArea)?;
        let (starts, start_nations) = players.unwrap_or_default();
        Ok(Self {
            version,
            side,
            area,
            starts,
            start_nations,
        })
    }

    pub fn version(&self) -> u32 {
        self.version
    }

    pub fn side(&self) -> usize {
        self.side
    }

    /// The six native bytes per cell, in file order.
    pub fn area(&self) -> &[u8] {
        &self.area
    }

    /// Player positions in original slot order.
    pub fn starts(&self) -> &[(u32, u32)] {
        &self.starts
    }

    /// Optional civilization codes in the same order as the start positions.
    pub fn start_nations(&self) -> &[Option<u8>] {
        &self.start_nations
    }

    /// Native bytes at column x, row y.
    pub fn cell(&self, x: usize, y: usize) -> Option<&[u8; CELL_BYTES]> {
        if x >= self.side || y >= self.side {
            return None;
        }
        let offset = (y * self.side + x) * CELL_BYTES;
        self.area[offset..offset + CELL_BYTES].try_into().ok()
    }

    /// Square RGB raster in row order, before display projection and overlays.
    pub fn global_rgb(&self) -> Vec<u8> {
        self.area
            .chunks_exact(CELL_BYTES)
            .flat_map(|cell| preview::color(cell[1], cell[2]))
            .collect()
    }
}

fn read_u32(bytes: &[u8]) -> u32 {
    u32::from_le_bytes(bytes.try_into().expect("fixed four-byte field"))
}

fn read_area(payload: &[u8]) -> Option<(usize, Vec<u8>)> {
    let prefix = decrypt(payload.get(..4)?, 6);
    let side = read_u32(&prefix) as usize;
    let length = side.checked_mul(side)?.checked_mul(CELL_BYTES)?;
    if payload.len() - 4 != length {
        return None;
    }
    let mut area = decrypt(payload, 6);
    area.drain(..4);
    Some((side, area))
}

fn decrypt(payload: &[u8], mut key: u8) -> Vec<u8> {
    payload
        .iter()
        .map(|byte| {
            let decoded = byte ^ key;
            key = (key << 1) ^ decoded;
            decoded
        })
        .collect()
}
