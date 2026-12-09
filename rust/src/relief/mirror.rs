use std::{error::Error, fmt};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum MirrorMode {
    #[default]
    None = 0,
    Long = 1,
    Short = 2,
    Both = 3,
}

#[derive(Debug)]
pub struct InvalidMirrorMode;

impl fmt::Display for InvalidMirrorMode {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "Mode miroir natif attendu entre 0 et 3")
    }
}

impl Error for InvalidMirrorMode {}

impl TryFrom<u8> for MirrorMode {
    type Error = InvalidMirrorMode;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::None),
            1 => Ok(Self::Long),
            2 => Ok(Self::Short),
            3 => Ok(Self::Both),
            _ => Err(InvalidMirrorMode),
        }
    }
}

impl MirrorMode {
    pub(super) fn long(self) -> bool {
        matches!(self, Self::Long | Self::Both)
    }

    pub(super) fn short(self) -> bool {
        matches!(self, Self::Short | Self::Both)
    }

    /// The antidiagonal reserves a strip of three cells in the native object
    /// and variant fields. The main diagonal reserves one.
    pub(super) fn reserved(self, side: usize, index: usize) -> bool {
        if self == Self::None {
            return false;
        }
        let row = index / side;
        let col = index % side;
        (self.long() && row == col) || (self.short() && (side - 2..=side).contains(&(row + col)))
    }

    pub(super) fn copy_fields<const N: usize>(self, side: usize, mut fields: [&mut [u8]; N]) {
        let mut copy = |source, dest| {
            for field in &mut fields {
                field[dest] = field[source];
            }
        };
        // Apply the antidiagonal first. The main diagonal reads that result.
        if self.short() {
            for col in 0..side - 1 {
                for row in 0..side - col - 1 {
                    copy(row * side + col, (side - 1 - col) * side + side - 1 - row);
                }
            }
        }
        if self.long() {
            for col in 1..side {
                for row in 0..col {
                    copy(row * side + col, col * side + row);
                }
            }
        }
    }
}
