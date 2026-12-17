use crate::{ObdDtc, ObdNrc, ObdSid, Pid, Readiness};
use core::fmt;

const INVALID: ObdNrc = ObdNrc::INCORRECT_MESSAGE_LENGTH_OR_INVALID_FORMAT;

/// Known IDs for a request editor. Unknown manufacturer IDs remain usable.
pub fn parameter_ids(mode: ObdSid) -> impl Iterator<Item = u8> {
    (0..=255u8).filter(move |&id| match (mode.raw(), id) {
        (1, 2) | (2, 1) => false,
        (1 | 2, _) => id % 32 == 0 || Pid::lookup(id).is_some(),
        (9, 0 | 2 | 4 | 6 | 8 | 10 | 11) => true,
        (6 | 8, _) => id % 32 == 0,
        _ => false,
    })
}
#[derive(Debug, Clone, Copy)]
pub struct ParameterName(pub ObdSid, pub u8);
impl fmt::Display for ParameterName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self(mode, id) = *self;
        if id.is_multiple_of(32) && mode.raw() != 5 {
            let kind = match mode.raw() {
                6 => "monitors",
                8 => "tests",
                9 => "info types",
                _ => "PIDs",
            };
            return write!(
                f,
                "Supported {kind} {:02X}–{:02X}",
                id + 1,
                id.saturating_add(32)
            );
        }
        match mode.raw() {
            1 | 2 => match Pid::lookup(id) {
                Some(pid) => pid.fmt(f),
                None => write!(f, "PID {id:02X}"),
            },
            9 => f.write_str(match id {
                2 => "VIN",
                4 => "Calibration ID",
                6 => "Calibration verification",
                8 => "In-use tracking (spark)",
                10 => "ECU name",
                11 => "In-use tracking (diesel)",
                _ => return write!(f, "Info type {id:02X}"),
            }),
            6 => write!(f, "Monitor {id:02X}"),
            _ => write!(f, "Test {id:02X}"),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SupportedIds {
    pub base: u8,
    pub mask: u32,
}
impl SupportedIds {
    pub fn ids(self) -> impl Iterator<Item = u8> {
        (0..32)
            .filter(move |i| self.mask & (0x8000_0000 >> i) != 0)
            .filter_map(move |i| self.base.checked_add(i + 1))
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MonitorResult {
    pub test_id: u8,
    pub scaling_id: u8,
    pub raw: u16,
    pub minimum: u16,
    pub maximum: u16,
}

#[derive(Debug, Clone, Copy)]
pub struct InfoRecords<'a> {
    bytes: &'a [u8],
    width: usize,
}
impl<'a> InfoRecords<'a> {
    pub fn records(self) -> impl ExactSizeIterator<Item = &'a [u8]> {
        self.bytes.chunks_exact(self.width)
    }
}
#[derive(Debug, Clone, Copy)]
pub enum VehicleInfo<'a> {
    Text(InfoRecords<'a>),
    Verification(&'a [[u8; 4]]),
    Other(&'a [u8]),
}
impl<'a> VehicleInfo<'a> {
    fn parse(id: u8, raw: &'a [u8]) -> Result<ObdValue<'a>, ObdNrc> {
        let (&count, body) = raw.split_first().ok_or(INVALID)?;
        let width = match id {
            2 => 17,
            4 => 16,
            6 => 4,
            10 => 20,
            _ => 0,
        };
        if width != 0 && (body.len() != width * usize::from(count) || (id == 2 && count != 1)) {
            return Err(INVALID);
        }
        let info = match width {
            0 => Self::Other(body),
            4 => Self::Verification(body.as_chunks::<4>().0),
            _ => Self::Text(InfoRecords { bytes: body, width }),
        };
        Ok(ObdValue::Vehicle { count, info })
    }
}

#[derive(Debug, Clone, Copy)]
pub enum ObdValue<'a> {
    Requested,
    Measurement {
        value: f64,
        unit: &'static str,
    },
    Readiness(Readiness),
    FreezeDtc(Option<ObdDtc>),
    Oxygen {
        volts: f64,
        trim: Option<f64>,
    },
    Wideband {
        lambda: f64,
        reading: f64,
        unit: &'static str,
    },
    Text(&'static str),
    Supported(SupportedIds),
    Monitor(MonitorResult),
    Vehicle {
        count: u8,
        info: VehicleInfo<'a>,
    },
    Raw(&'a [u8]),
}

#[derive(Debug, Clone, Copy)]
pub struct Parameter<'a> {
    pub id: u8,
    pub frame: Option<u8>,
    pub raw: &'a [u8],
    pub value: ObdValue<'a>,
}

/// A validated sequence of borrowed parameter records.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Parameters<'a> {
    mode: ObdSid,
    response: bool,
    data: &'a [u8],
}
impl<'a> Parameters<'a> {
    pub(crate) fn parse(mode: ObdSid, response: bool, data: &'a [u8]) -> Result<Self, ObdNrc> {
        if data.is_empty() {
            return Err(INVALID);
        }
        let records = Self {
            mode,
            response,
            data,
        };
        let mut check = records;
        while !check.data.is_empty() {
            check.read()?;
        }
        Ok(records)
    }
    pub const fn as_bytes(self) -> &'a [u8] {
        self.data
    }
    pub fn records(mut self) -> impl Iterator<Item = Parameter<'a>> {
        core::iter::from_fn(move || self.read().ok())
    }
    fn read(&mut self) -> Result<Parameter<'a>, ObdNrc> {
        let (&id, mut rest) = self.data.split_first().ok_or(INVALID)?;
        let mode = self.mode.raw();
        let frame = if mode == 2 {
            let (&n, tail) = rest.split_first().ok_or(INVALID)?;
            rest = tail;
            Some(n)
        } else {
            None
        };
        let (len, value) = if !self.response {
            (if mode == 1 { 0 } else { rest.len() }, ObdValue::Requested)
        } else if mode != 5 && id.is_multiple_of(32) {
            let (mask, _) = rest.split_first_chunk::<4>().ok_or(INVALID)?;
            (
                4,
                ObdValue::Supported(SupportedIds {
                    base: id,
                    mask: u32::from_be_bytes(*mask),
                }),
            )
        } else if matches!(mode, 1 | 2)
            && let Some(pid) = Pid::lookup(id)
        {
            (
                pid.width(),
                pid.decode(rest.get(..pid.width()).ok_or(INVALID)?)?,
            )
        } else if mode == 6 {
            let b = rest.get(..8).ok_or(INVALID)?;
            let word = |i: usize| u16::from_be_bytes([b[i], b[i + 1]]);
            (
                8,
                ObdValue::Monitor(MonitorResult {
                    test_id: b[0],
                    scaling_id: b[1],
                    raw: word(2),
                    minimum: word(4),
                    maximum: word(6),
                }),
            )
        } else if mode == 9 {
            (rest.len(), VehicleInfo::parse(id, rest)?)
        } else {
            // An unknown width ends the record walk. Never guess the next boundary.
            (rest.len(), ObdValue::Raw(rest))
        };
        let (raw, tail) = rest.split_at(len);
        self.data = tail;
        Ok(Parameter {
            id,
            frame,
            raw,
            value,
        })
    }
}
