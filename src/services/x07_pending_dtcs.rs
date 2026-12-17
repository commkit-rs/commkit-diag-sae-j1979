use crate::{ObdService, ObdSid};

#[allow(non_camel_case_types)]
pub struct x07_PendingDtcs;
impl ObdService for x07_PendingDtcs {
    crate::service::service_conversions!();
    const SID: u8 = ObdSid::PENDING_DTCS.raw();
    type Request<'a> = x07_PendingDtcsRequest;
    type Response<'a> = x07_PendingDtcsResponse<'a>;
    fn matches_response(_request: &Self::Request<'_>, _response: &Self::Response<'_>) -> bool {
        true
    }
}

empty_payload!(x07_PendingDtcsRequest, ObdServiceRequest);
dtc_payload!(x07_PendingDtcsResponse);
