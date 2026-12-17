use crate::{ObdService, ObdSid};

#[allow(non_camel_case_types)]
pub struct x03_StoredDtcs;
impl ObdService for x03_StoredDtcs {
    crate::service::service_conversions!();
    const SID: u8 = ObdSid::STORED_DTCS.raw();
    type Request<'a> = x03_StoredDtcsRequest;
    type Response<'a> = x03_StoredDtcsResponse<'a>;
    fn matches_response(_request: &Self::Request<'_>, _response: &Self::Response<'_>) -> bool {
        true
    }
}

empty_payload!(x03_StoredDtcsRequest, ObdServiceRequest);
dtc_payload!(x03_StoredDtcsResponse);
