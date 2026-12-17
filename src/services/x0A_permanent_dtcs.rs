use crate::{ObdService, ObdSid};

#[allow(non_camel_case_types)]
pub struct x0A_PermanentDtcs;
impl ObdService for x0A_PermanentDtcs {
    crate::service::service_conversions!();
    const SID: u8 = ObdSid::PERMANENT_DTCS.raw();
    type Request<'a> = x0A_PermanentDtcsRequest;
    type Response<'a> = x0A_PermanentDtcsResponse<'a>;
    fn matches_response(_request: &Self::Request<'_>, _response: &Self::Response<'_>) -> bool {
        true
    }
}

empty_payload!(x0A_PermanentDtcsRequest, ObdServiceRequest);
dtc_payload!(x0A_PermanentDtcsResponse);
