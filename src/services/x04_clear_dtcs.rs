use crate::{ObdService, ObdSid};

#[allow(non_camel_case_types)]
pub struct x04_ClearDtcs;
impl ObdService for x04_ClearDtcs {
    crate::service::service_conversions!();
    const SID: u8 = ObdSid::CLEAR_DTCS.raw();
    type Request<'a> = x04_ClearDtcsRequest;
    type Response<'a> = x04_ClearDtcsResponse;
    fn matches_response(_request: &Self::Request<'_>, _response: &Self::Response<'_>) -> bool {
        true
    }
}

empty_payload!(x04_ClearDtcsRequest, ObdServiceRequest);
empty_payload!(x04_ClearDtcsResponse, ObdServiceResponse);
