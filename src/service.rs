use crate::nrc::ObdNrc;

/// A synchronous writer into caller-owned storage. Used for type-erased dispatch
/// because the standard conversion traits are not dyn-compatible.
pub type ObdEncodeFn<'a> = dyn Fn(&mut [u8]) -> Result<usize, ObdNrc> + 'a;

/// Static representation of an OBD-II service and its requests/responses.
pub trait ObdService {
    const SID: u8;
    type Request<'a>: ObdServiceRequest<'a>;
    type Response<'a>: ObdServiceResponse<'a>;

    fn request_from(pdu: &[u8]) -> Result<Self::Request<'_>, ObdNrc> {
        Self::Request::try_from(payload(pdu, Self::SID)?)
    }
    fn request_to(request: &Self::Request<'_>, out: &mut [u8]) -> Result<usize, ObdNrc>;
    fn response_from(pdu: &[u8]) -> Result<Self::Response<'_>, ObdNrc> {
        Self::Response::try_from(payload(pdu, crate::positive_response_sid(Self::SID))?)
    }
    fn response_to(response: &Self::Response<'_>, out: &mut [u8]) -> Result<usize, ObdNrc>;

    /// Checks request-specific echoes, including services without echo fields.
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool;
}

pub(crate) fn encode(sid: u8, payload: &ObdEncodeFn<'_>, out: &mut [u8]) -> Result<usize, ObdNrc> {
    let (header, body) = out.split_first_mut().ok_or(ObdNrc::RESPONSE_TOO_LONG)?;
    let len = payload(body)?;
    if len > body.len() {
        return Err(ObdNrc::RESPONSE_TOO_LONG);
    }
    *header = sid;
    Ok(len + 1)
}

fn payload(pdu: &[u8], expected_sid: u8) -> Result<&[u8], ObdNrc> {
    match pdu.split_first() {
        Some((&sid, body)) if sid == expected_sid => Ok(body),
        _ => Err(ObdNrc::INCORRECT_MESSAGE_LENGTH_OR_INVALID_FORMAT),
    }
}

/// An OBD-II service request payload (everything after the SID).
pub trait ObdServiceRequest<'a>: TryFrom<&'a [u8], Error = ObdNrc> {}
/// An OBD-II service positive response payload (everything after the response SID).
pub trait ObdServiceResponse<'a>: TryFrom<&'a [u8], Error = ObdNrc> {}

// The concrete payload remains borrowed and is encoded directly into the
// supplied destination. No heap allocation or full-message temporary.
macro_rules! impl_payload_conversion {
    ($payload:ty) => {
        impl<'buf> TryFrom<(&$payload, &'buf mut [u8])> for $crate::Encoded<'buf> {
            type Error = $crate::ObdNrc;
            fn try_from(
                (payload, buffer): (&$payload, &'buf mut [u8]),
            ) -> Result<Self, Self::Error> {
                let len = payload.encode_into(buffer)?;
                Ok(Self::new(&buffer[..len]))
            }
        }
    };
}
pub(crate) use impl_payload_conversion;

// Concrete conversions resolve here so generic callers of ObdService do not
// need to repeat higher-ranked bounds for every request and response lifetime.
macro_rules! service_conversions {
    () => {
        fn request_to(
            request: &Self::Request<'_>,
            out: &mut [u8],
        ) -> Result<usize, $crate::ObdNrc> {
            $crate::service::encode(
                Self::SID,
                &|body| {
                    let encoded: $crate::Encoded<'_> = (request, body).try_into()?;
                    Ok(encoded.len())
                },
                out,
            )
        }
        fn response_to(
            response: &Self::Response<'_>,
            out: &mut [u8],
        ) -> Result<usize, $crate::ObdNrc> {
            $crate::service::encode(
                $crate::positive_response_sid(Self::SID),
                &|body| {
                    let encoded: $crate::Encoded<'_> = (response, body).try_into()?;
                    Ok(encoded.len())
                },
                out,
            )
        }
    };
}
pub(crate) use service_conversions;
