use commkit::{Message, MessageBuffer};

use crate::services::x7F_NegativeResponse;
use crate::{ObdNrc, ObdService, ObdSid, Parameters, TroubleCodes};

pub type ResponseEnvelope<'a> = commkit_diag::ResponseEnvelope<'a, ObdNrc>;

/// Classify a reply before checking service-specific positive-response echoes.
pub fn classify_response(sid: u8, pdu: &[u8]) -> ResponseEnvelope<'_> {
    commkit_diag::classify_response(sid, None, pdu, |payload| {
        let n = x7F_NegativeResponse::try_from(payload).ok()?;
        Some((None, n.nrc))
    })
}

pub struct ObdMessage<M: Message> {
    inner: M,
}

impl<M: Message> ObdMessage<M> {
    pub fn parse(inner: M) -> Result<Self, ObdNrc> {
        if inner.as_bytes().is_empty() {
            return Err(ObdNrc::INCORRECT_MESSAGE_LENGTH_OR_INVALID_FORMAT);
        }
        Ok(Self { inner })
    }

    /// Builds directly in owned or borrowed message storage. Capacity errors leave
    /// the existing payload intact; no scratch message or implicit truncation.
    pub fn build(mut inner: M, sid: u8, payload: &[u8]) -> Result<Self, ObdNrc>
    where
        M: MessageBuffer,
    {
        commkit_diag::write_message(&mut inner, sid, payload).ok_or(ObdNrc::RESPONSE_TOO_LONG)?;
        Ok(Self { inner })
    }

    pub fn decode(&self) -> Result<ObdPdu<'_>, ObdNrc> {
        ObdPdu::try_from(self.inner.as_bytes())
    }

    pub fn service_id(&self) -> u8 {
        self.inner.as_bytes()[0]
    }

    /// The bytes after the SID.
    pub fn payload(&self) -> &[u8] {
        &self.inner.as_bytes()[1..]
    }

    pub fn into_inner(self) -> M {
        self.inner
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObdKind {
    Request,
    Response,
    Negative,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObdPayload<'a> {
    Parameters(Parameters<'a>),
    Dtcs(TroubleCodes<'a>),
    Negative(ObdNrc),
    Empty,
}

/// A complete application PDU, borrowed directly from the transport or capture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObdPdu<'a> {
    pub mode: ObdSid,
    pub kind: ObdKind,
    pub payload: ObdPayload<'a>,
}

fn parse_service<'a, S: ObdService>(
    data: &'a [u8],
    response: bool,
) -> Result<ObdPayload<'a>, ObdNrc>
where
    S::Request<'a>: Into<ObdPayload<'a>>,
    S::Response<'a>: Into<ObdPayload<'a>>,
{
    if response {
        S::response_from(data).map(Into::into)
    } else {
        S::request_from(data).map(Into::into)
    }
}

impl<'a> TryFrom<&'a [u8]> for ObdPdu<'a> {
    type Error = ObdNrc;
    fn try_from(data: &'a [u8]) -> Result<Self, ObdNrc> {
        use crate::services::*;
        let (&sid, body) = data
            .split_first()
            .ok_or(ObdNrc::INCORRECT_MESSAGE_LENGTH_OR_INVALID_FORMAT)?;
        if sid == x7F_NegativeResponse::SID {
            let negative = x7F_NegativeResponse::try_from(body)?;
            return Ok(Self {
                mode: ObdSid::new(negative.request_sid),
                kind: ObdKind::Negative,
                payload: ObdPayload::Negative(negative.nrc),
            });
        }
        let offset = crate::OBD_PROTOCOL_POSITIVE_RESPONSE_SID_OFFSET;
        let response = sid & offset != 0;
        let mode = ObdSid::new(sid & !offset);
        let payload = match mode.raw() {
            0x01 => parse_service::<x01_CurrentData>(data, response)?,
            0x02 => parse_service::<x02_FreezeFrame>(data, response)?,
            0x03 => parse_service::<x03_StoredDtcs>(data, response)?,
            0x04 => parse_service::<x04_ClearDtcs>(data, response)?,
            0x05 => parse_service::<x05_OxygenSensorTests>(data, response)?,
            0x06 => parse_service::<x06_OnBoardMonitors>(data, response)?,
            0x07 => parse_service::<x07_PendingDtcs>(data, response)?,
            0x08 => parse_service::<x08_ControlOperation>(data, response)?,
            0x09 => parse_service::<x09_VehicleInformation>(data, response)?,
            0x0A => parse_service::<x0A_PermanentDtcs>(data, response)?,
            _ => return Err(ObdNrc::SERVICE_NOT_SUPPORTED),
        };
        Ok(Self {
            mode,
            kind: if response {
                ObdKind::Response
            } else {
                ObdKind::Request
            },
            payload,
        })
    }
}
