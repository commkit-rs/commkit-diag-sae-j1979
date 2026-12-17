/// OBD SID
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObdSid(u8);

impl ObdSid {
    pub const fn new(raw: u8) -> Self {
        Self(raw)
    }

    pub const fn raw(self) -> u8 {
        self.0
    }

    pub const CURRENT_DATA: Self = Self(0x01);
    pub const FREEZE_FRAME: Self = Self(0x02);
    pub const STORED_DTCS: Self = Self(0x03);
    pub const CLEAR_DTCS: Self = Self(0x04);
    pub const OXYGEN_SENSOR_TESTS: Self = Self(0x05);
    pub const ON_BOARD_MONITORS: Self = Self(0x06);
    pub const PENDING_DTCS: Self = Self(0x07);
    pub const CONTROL_OPERATION: Self = Self(0x08);
    pub const VEHICLE_INFORMATION: Self = Self(0x09);
    pub const PERMANENT_DTCS: Self = Self(0x0A);
    pub const NEGATIVE_RESPONSE: Self = Self(0x7F);
    pub const fn name(self) -> Option<&'static str> {
        Some(match self.0 {
            0x01 => "Current data",
            0x02 => "Freeze frame",
            0x03 => "Stored DTCs",
            0x04 => "Clear DTCs and readiness",
            0x05 => "Oxygen sensor tests (legacy)",
            0x06 => "On-board monitors",
            0x07 => "Pending DTCs",
            0x08 => "Control operation",
            0x09 => "Vehicle information",
            0x0A => "Permanent DTCs",
            0x7F => "Negative response",
            _ => return None,
        })
    }
}
