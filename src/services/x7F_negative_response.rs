use crate::nrc::ObdNrc;
use crate::service::ObdServiceResponse;

/// Negative response with the rejected request mode and reason.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x7F_NegativeResponse {
    pub request_sid: u8,
    pub nrc: ObdNrc,
}

impl x7F_NegativeResponse {
    pub const SID: u8 = 0x7F;
    pub const LEN: usize = 2;

    pub const fn new(request_sid: u8, nrc: ObdNrc) -> Self {
        Self { request_sid, nrc }
    }

    pub const fn is_response_pending(&self) -> bool {
        self.nrc.is_response_pending()
    }
}

impl<'a> TryFrom<&'a [u8]> for x7F_NegativeResponse {
    type Error = ObdNrc;

    fn try_from(data: &'a [u8]) -> Result<Self, ObdNrc> {
        if data.len() != Self::LEN || data[1] == ObdNrc::POSITIVE_RESPONSE.raw() {
            return Err(ObdNrc::INCORRECT_MESSAGE_LENGTH_OR_INVALID_FORMAT);
        }
        Ok(Self {
            request_sid: data[0],
            nrc: ObdNrc::new(data[1]),
        })
    }
}

crate::service::impl_payload_conversion!(x7F_NegativeResponse);

impl x7F_NegativeResponse {
    fn encode_into(&self, buf: &mut [u8]) -> Result<usize, ObdNrc> {
        if self.nrc == ObdNrc::POSITIVE_RESPONSE {
            return Err(ObdNrc::INCORRECT_MESSAGE_LENGTH_OR_INVALID_FORMAT);
        }
        if buf.len() < Self::LEN {
            return Err(ObdNrc::RESPONSE_TOO_LONG);
        }
        buf[0] = self.request_sid;
        buf[1] = self.nrc.raw();
        Ok(Self::LEN)
    }
}

impl<'a> ObdServiceResponse<'a> for x7F_NegativeResponse {}
