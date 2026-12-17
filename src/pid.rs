//! SAE J1979 current-data and freeze-frame parameters. Width is also
//! needed to locate the next PID in a multi-parameter response.
use crate::ObdValue;
use core::fmt;

#[derive(Debug, Clone, Copy)]
enum Format {
    Raw(usize),
    Linear(usize, f64, f64, &'static str),
    Status,
    TroubleCode,
    Oxygen,
    Wideband(bool),
    Evap(f64),
    Fuel,
}

#[derive(Debug, Clone, Copy)]
pub struct Pid {
    id: u8,
    name: &'static str,
    format: Format,
}
use Format::*;

impl Pid {
    pub const fn id(&self) -> u8 {
        self.id
    }
    pub fn lookup(pid: u8) -> Option<Pid> {
        let percent = || Linear(1, 100. / 255., 0., "%");
        let trim = || Linear(1, 100. / 128., -100., "%");
        let temp = || Linear(1, 1., -40., "°C");
        let kpa = || Linear(1, 1., 0., "kPa");
        let (name, format) = match pid {
            0x01 => ("Monitor status", Status),
            0x02 => ("Freeze-frame DTC", TroubleCode),
            0x03 => ("Fuel system status", Raw(2)),
            0x04 => ("Calculated load", percent()),
            0x05 => ("Coolant temperature", temp()),
            0x06 => ("Short fuel trim B1", trim()),
            0x07 => ("Long fuel trim B1", trim()),
            0x08 => ("Short fuel trim B2", trim()),
            0x09 => ("Long fuel trim B2", trim()),
            0x0A => ("Fuel pressure", Linear(1, 3., 0., "kPa")),
            0x0B => ("Intake manifold pressure", kpa()),
            0x0C => ("Engine speed", Linear(2, 0.25, 0., "rpm")),
            0x0D => ("Vehicle speed", Linear(1, 1., 0., "km/h")),
            0x0E => ("Timing advance", Linear(1, 0.5, -64., "°")),
            0x0F => ("Intake air temperature", temp()),
            0x10 => ("Mass air flow", Linear(2, 0.01, 0., "g/s")),
            0x11 => ("Throttle position", percent()),
            0x12 => ("Secondary air status", Raw(1)),
            0x13 | 0x1D => ("Oxygen sensors present", Raw(1)),
            0x14..=0x1B => ("Oxygen sensor", Oxygen),
            0x1C => ("OBD standard", Raw(1)),
            0x1E => ("Auxiliary input", Raw(1)),
            0x1F => ("Engine run time", Linear(2, 1., 0., "s")),
            0x21 => ("Distance with MIL on", Linear(2, 1., 0., "km")),
            0x22 => ("Relative rail pressure", Linear(2, 0.079, 0., "kPa")),
            0x23 => ("Rail gauge pressure", Linear(2, 10., 0., "kPa")),
            0x24..=0x2B => ("Wideband oxygen sensor", Wideband(false)),
            0x2C => ("Commanded EGR", percent()),
            0x2D => ("EGR error", trim()),
            0x2E => ("Evaporative purge", percent()),
            0x2F => ("Fuel level", percent()),
            0x30 => ("Warm-ups since clearing", Linear(1, 1., 0., "")),
            0x31 => ("Distance since clearing", Linear(2, 1., 0., "km")),
            0x32 => ("EVAP vapor pressure", Evap(0.25)),
            0x33 => ("Barometric pressure", kpa()),
            0x34..=0x3B => ("Wideband oxygen sensor", Wideband(true)),
            0x3C..=0x3F => ("Catalyst temperature", Linear(2, 0.1, -40., "°C")),
            0x41 => ("Drive cycle monitors", Raw(4)),
            0x42 => ("Control module voltage", Linear(2, 0.001, 0., "V")),
            0x43 => ("Absolute load", Linear(2, 100. / 255., 0., "%")),
            0x44 => (
                "Commanded equivalence ratio",
                Linear(2, 1. / 32768., 0., ""),
            ),
            0x45 => ("Relative throttle", percent()),
            0x46 => ("Ambient air temperature", temp()),
            0x47 => ("Throttle position B", percent()),
            0x48 => ("Throttle position C", percent()),
            0x49 => ("Accelerator pedal D", percent()),
            0x4A => ("Accelerator pedal E", percent()),
            0x4B => ("Accelerator pedal F", percent()),
            0x4C => ("Commanded throttle", percent()),
            0x4D => ("Time with MIL on", Linear(2, 1., 0., "min")),
            0x4E => ("Time since clearing", Linear(2, 1., 0., "min")),
            0x4F => ("Maximum sensor values", Raw(4)),
            0x50 => ("Maximum mass air flow", Raw(4)),
            0x51 => ("Fuel type", Fuel),
            0x52 => ("Ethanol content", percent()),
            0x53 => ("Absolute EVAP pressure", Linear(2, 0.005, 0., "kPa")),
            0x54 => ("EVAP pressure", Evap(1.)),
            0x55..=0x58 => ("Secondary oxygen trim", Raw(2)),
            0x59 => ("Absolute rail pressure", Linear(2, 10., 0., "kPa")),
            0x5A => ("Relative pedal position", percent()),
            0x5B => ("Hybrid battery life", percent()),
            0x5C => ("Engine oil temperature", temp()),
            0x5D => ("Injection timing", Linear(2, 1. / 128., -210., "°")),
            0x5E => ("Fuel rate", Linear(2, 0.05, 0., "L/h")),
            0x5F => ("Emission standard", Raw(1)),
            0x61 => ("Demanded torque", Linear(1, 1., -125., "%")),
            0x62 => ("Actual torque", Linear(1, 1., -125., "%")),
            0x63 => ("Reference torque", Linear(2, 1., 0., "N·m")),
            0x64 => ("Engine torque points", Raw(5)),
            0xA6 => ("Odometer", Linear(4, 0.1, 0., "km")),
            _ => return None,
        };
        Some(Pid {
            id: pid,
            name,
            format,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Readiness([u8; 4]);

impl Readiness {
    pub const fn mil(self) -> bool {
        self.0[0] & 128 != 0
    }
    pub const fn dtc_count(self) -> u8 {
        self.0[0] & 127
    }
    pub const fn compression_ignition(self) -> bool {
        self.0[1] & 8 != 0
    }

    /// Supported monitor names and completion flags.
    pub fn monitors(self) -> impl Iterator<Item = (&'static str, bool)> {
        let b = self.0;
        let engine = if self.compression_ignition() {
            [
                "NMHC catalyst",
                "NOx/SCR",
                "",
                "Boost pressure",
                "",
                "Exhaust gas sensor",
                "Particulate filter",
                "EGR/VVT",
            ]
        } else {
            [
                "Catalyst",
                "Heated catalyst",
                "EVAP",
                "Secondary air",
                "Gasoline particulate filter",
                "Oxygen sensor",
                "Oxygen sensor heater",
                "EGR/VVT",
            ]
        };

        let common = ["Misfire", "Fuel system", "Components"];
        common
            .into_iter()
            .enumerate()
            .filter_map(move |(i, name)| {
                (b[1] & (1 << i) != 0).then_some((name, b[1] & (0x10 << i) == 0))
            })
            .chain(engine.into_iter().enumerate().filter_map(move |(i, name)| {
                (!name.is_empty() && b[2] & (1 << i) != 0).then_some((name, b[3] & (1 << i) == 0))
            }))
    }
}

impl fmt::Display for Pid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let id = self.id;
        match id {
            0x14..=0x1B | 0x24..=0x2B | 0x34..=0x3B => write!(f, "{} {}", self.name, (id & 15) - 3),
            0x3C..=0x3F => write!(f, "{} B{}S{}", self.name, 1 + (id & 1), 1 + ((id >> 1) & 1)),
            _ => f.write_str(self.name),
        }
    }
}

impl Pid {
    pub fn width(&self) -> usize {
        match self.format {
            Raw(n) | Linear(n, ..) => n,
            Status | Wideband(_) => 4,
            TroubleCode | Oxygen | Evap(_) => 2,
            Fuel => 1,
        }
    }

    pub fn decode<'a>(&self, b: &'a [u8]) -> Result<ObdValue<'a>, crate::ObdNrc> {
        if b.len() != self.width() {
            return Err(crate::ObdNrc::INCORRECT_MESSAGE_LENGTH_OR_INVALID_FORMAT);
        }
        let a = b[0];
        let word = |i: usize| u16::from_be_bytes([b[i], b[i + 1]]) as f64;
        Ok(match self.format {
            Linear(_, scale, offset, unit) => {
                let raw = b.iter().fold(0u32, |n, v| (n << 8) | u32::from(*v));
                ObdValue::Measurement {
                    value: raw as f64 * scale + offset,
                    unit,
                }
            }
            Evap(scale) => ObdValue::Measurement {
                value: i16::from_be_bytes([a, b[1]]) as f64 * scale,
                unit: "Pa",
            },
            Status => ObdValue::Readiness(Readiness([a, b[1], b[2], b[3]])),
            TroubleCode => ObdValue::FreezeDtc(crate::ObdDtc::from_bytes([a, b[1]])),
            Oxygen => ObdValue::Oxygen {
                volts: a as f64 / 200.,
                trim: (b[1] != 255).then_some((b[1] as f64 - 128.) * 100. / 128.),
            },
            Wideband(current) => ObdValue::Wideband {
                lambda: word(0) / 32768.,
                reading: if current {
                    word(2) / 256. - 128.
                } else {
                    word(2) / 8192.
                },
                unit: if current { "mA" } else { "V" },
            },
            Fuel => match a {
                1 => ObdValue::Text("Gasoline"),
                2 => ObdValue::Text("Methanol"),
                3 => ObdValue::Text("Ethanol"),
                4 => ObdValue::Text("Diesel"),
                5 => ObdValue::Text("LPG"),
                6 => ObdValue::Text("CNG"),
                7 => ObdValue::Text("Propane"),
                8 => ObdValue::Text("Electric"),

                _ => ObdValue::Raw(b),
            },
            Raw(_) => ObdValue::Raw(b),
        })
    }
}
