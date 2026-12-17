use commkit::{Message, MessageBuffer};

use crate::positive_response_sid;
use crate::services::x7F_NegativeResponse;
use crate::{ObdNrc, ObdService, ObdSid, Parameters, TroubleCodes};

pub(crate) enum ResponseEnvelope<'a> {
    Positive(&'a [u8]),
    Negative(ObdNrc),
    Unmatched,
    Malformed,
}

pub(crate) fn classify_response(sid: u8, pdu: &[u8]) -> ResponseEnvelope<'_> {
    if pdu.starts_with(&[x7F_NegativeResponse::SID, sid]) {
        return match x7F_NegativeResponse::try_from(&pdu[1..]) {
            Ok(negative) => ResponseEnvelope::Negative(negative.nrc),
            Err(_) => ResponseEnvelope::Malformed,
        };
    }
    if let Some((&response_sid, payload)) = pdu.split_first()
        && response_sid != x7F_NegativeResponse::SID
        && response_sid == positive_response_sid(sid)
    {
        return ResponseEnvelope::Positive(payload);
    }
    ResponseEnvelope::Unmatched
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
        let len = payload
            .len()
            .checked_add(1)
            .ok_or(ObdNrc::RESPONSE_TOO_LONG)?;
        if inner.capacity() < len {
            return Err(ObdNrc::RESPONSE_TOO_LONG);
        }
        inner.storage_mut()[0] = sid;
        inner.storage_mut()[1..len].copy_from_slice(payload);
        inner.set_len(len).map_err(|_| ObdNrc::RESPONSE_TOO_LONG)?;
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
