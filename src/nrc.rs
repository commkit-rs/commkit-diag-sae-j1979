/// OBD NRC
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObdNrc(u8);

impl ObdNrc {
    pub const fn new(raw: u8) -> Self {
        Self(raw)
    }

    pub const fn raw(self) -> u8 {
        self.0
    }

    pub const fn suppress_for_functional(self) -> bool {
        matches!(self.0, 0x11 | 0x12 | 0x31)
    }

    pub const fn is_response_pending(self) -> bool {
        self.0 == Self::REQUEST_CORRECTLY_RECEIVED_RESPONSE_PENDING.0
    }

    pub const POSITIVE_RESPONSE: Self = Self(0x00);

    pub const GENERAL_REJECT: Self = Self(0x10);
    pub const SERVICE_NOT_SUPPORTED: Self = Self(0x11);
    pub const SUB_FUNCTION_NOT_SUPPORTED: Self = Self(0x12);
    pub const INCORRECT_MESSAGE_LENGTH_OR_INVALID_FORMAT: Self = Self(0x13);
    pub const RESPONSE_TOO_LONG: Self = Self(0x14);

    pub const BUSY_REPEAT_REQUEST: Self = Self(0x21);
    pub const CONDITIONS_NOT_CORRECT: Self = Self(0x22);
    pub const REQUEST_OUT_OF_RANGE: Self = Self(0x31);
    pub const REQUEST_CORRECTLY_RECEIVED_RESPONSE_PENDING: Self = Self(0x78);
}
