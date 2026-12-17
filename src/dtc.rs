use crate::ObdNrc;
use core::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObdDtc(u16);

impl ObdDtc {
    pub const fn from_bytes(bytes: [u8; 2]) -> Option<Self> {
        match u16::from_be_bytes(bytes) {
            0 => None,
            n => Some(Self(n)),
        }
    }
    pub const fn raw(self) -> u16 {
        self.0
    }
}
impl fmt::Display for ObdDtc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let family = ['P', 'C', 'B', 'U'][(self.0 >> 14) as usize];
        write!(f, "{family}{:04X}", self.0 & 0x3fff)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TroubleCodes<'a>(&'a [u8]);
impl<'a> TroubleCodes<'a> {
    pub fn parse(data: &'a [u8]) -> Result<Self, ObdNrc> {
        // Accept count-prefixed CAN replies and legacy uncounted pairs.
        if data.is_empty() || (data.len() % 2 == 1 && usize::from(data[0]) * 2 + 1 != data.len()) {
            return Err(ObdNrc::INCORRECT_MESSAGE_LENGTH_OR_INVALID_FORMAT);
        }
        Ok(Self(data))
    }
    pub const fn as_bytes(self) -> &'a [u8] {
        self.0
    }
    pub fn codes(self) -> impl Iterator<Item = ObdDtc> + 'a {
        self.0[self.0.len() % 2..]
            .as_chunks::<2>()
            .0
            .iter()
            .copied()
            .filter_map(ObdDtc::from_bytes)
    }
}
