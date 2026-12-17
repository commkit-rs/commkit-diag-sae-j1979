// Modes share three wire layouts. Keep the request and response types distinct
// so a payload from one mode cannot accidentally be sent on another.
macro_rules! borrowed_payload {
    ($name:ident,$role:ident,$inner:ident,$accessor:ident,$variant:ident) => {
        #[allow(non_camel_case_types)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct $name<'a>(crate::$inner<'a>);
        impl<'a> $name<'a> {
            pub const fn $accessor(&self) -> crate::$inner<'a> {
                self.0
            }
            pub const fn as_bytes(&self) -> &'a [u8] {
                self.0.as_bytes()
            }
            pub const fn encoded_len(&self) -> usize {
                self.as_bytes().len()
            }
            fn encode_into(&self, buf: &mut [u8]) -> Result<usize, crate::ObdNrc> {
                let len = self.encoded_len();
                buf.get_mut(..len)
                    .ok_or(crate::ObdNrc::RESPONSE_TOO_LONG)?
                    .copy_from_slice(self.as_bytes());
                Ok(len)
            }
        }
        impl<'a> crate::$role<'a> for $name<'a> {}
        impl<'a> From<$name<'a>> for crate::ObdPayload<'a> {
            fn from(v: $name<'a>) -> Self {
                Self::$variant(v.0)
            }
        }
        crate::service::impl_payload_conversion!($name<'_>);
    };
}
macro_rules! parameter_payload {
    ($name:ident,$role:ident,$service:ident,$response:literal,|$data:ident| $valid:expr) => {
        borrowed_payload!($name, $role, Parameters, parameters, Parameters);
        impl<'a> TryFrom<&'a [u8]> for $name<'a> {
            type Error = crate::ObdNrc;
            fn try_from($data: &'a [u8]) -> Result<Self, Self::Error> {
                if !($valid) {
                    return Err(crate::ObdNrc::INCORRECT_MESSAGE_LENGTH_OR_INVALID_FORMAT);
                }
                crate::Parameters::parse(crate::ObdSid::new($service::SID), $response, $data)
                    .map(Self)
            }
        }
    };
}
macro_rules! dtc_payload {
    ($name:ident) => {
        borrowed_payload!($name, ObdServiceResponse, TroubleCodes, trouble_codes, Dtcs);
        impl<'a> TryFrom<&'a [u8]> for $name<'a> {
            type Error = crate::ObdNrc;
            fn try_from(data: &'a [u8]) -> Result<Self, Self::Error> {
                crate::TroubleCodes::parse(data).map(Self)
            }
        }
    };
}
macro_rules! empty_payload {
    ($name:ident,$role:ident) => {
        #[allow(non_camel_case_types)]
        #[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
        pub struct $name;
        impl $name {
            fn encode_into(&self, _buf: &mut [u8]) -> Result<usize, crate::ObdNrc> {
                Ok(0)
            }
        }
        impl<'a> TryFrom<&'a [u8]> for $name {
            type Error = crate::ObdNrc;
            fn try_from(data: &'a [u8]) -> Result<Self, Self::Error> {
                if data.is_empty() {
                    Ok(Self)
                } else {
                    Err(crate::ObdNrc::INCORRECT_MESSAGE_LENGTH_OR_INVALID_FORMAT)
                }
            }
        }
        impl<'a> crate::$role<'a> for $name {}
        impl From<$name> for crate::ObdPayload<'_> {
            fn from(_v: $name) -> Self {
                Self::Empty
            }
        }
        crate::service::impl_payload_conversion!($name);
    };
}
mod x01_current_data;
mod x02_freeze_frame;
mod x03_stored_dtcs;
mod x04_clear_dtcs;
mod x05_oxygen_sensor_tests;
mod x06_on_board_monitors;
mod x07_pending_dtcs;
mod x08_control_operation;
mod x09_vehicle_information;
#[allow(non_snake_case)]
mod x0A_permanent_dtcs;
#[allow(non_snake_case)]
mod x7F_negative_response;

pub use x0A_permanent_dtcs::*;
pub use x01_current_data::*;
pub use x02_freeze_frame::*;
pub use x03_stored_dtcs::*;
pub use x04_clear_dtcs::*;
pub use x05_oxygen_sensor_tests::*;
pub use x06_on_board_monitors::*;
pub use x07_pending_dtcs::*;
pub use x7F_negative_response::x7F_NegativeResponse;
pub use x08_control_operation::*;
pub use x09_vehicle_information::*;
