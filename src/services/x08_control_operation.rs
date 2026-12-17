use crate::{ObdService, ObdSid};

#[allow(non_camel_case_types)]
pub struct x08_ControlOperation;
impl ObdService for x08_ControlOperation {
    crate::service::service_conversions!();
    const SID: u8 = ObdSid::CONTROL_OPERATION.raw();
    type Request<'a> = x08_ControlOperationRequest<'a>;
    type Response<'a> = x08_ControlOperationResponse<'a>;
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool {
        request.as_bytes()[0] == response.as_bytes()[0]
    }
}

parameter_payload!(
    x08_ControlOperationRequest,
    ObdServiceRequest,
    x08_ControlOperation,
    false,
    |data| !data.is_empty()
);
parameter_payload!(
    x08_ControlOperationResponse,
    ObdServiceResponse,
    x08_ControlOperation,
    true,
    |data| !data.is_empty()
);
