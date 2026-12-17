use crate::{ObdService, ObdSid};

#[allow(non_camel_case_types)]
pub struct x02_FreezeFrame;
impl ObdService for x02_FreezeFrame {
    crate::service::service_conversions!();
    const SID: u8 = ObdSid::FREEZE_FRAME.raw();
    type Request<'a> = x02_FreezeFrameRequest<'a>;
    type Response<'a> = x02_FreezeFrameResponse<'a>;
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool {
        response.as_bytes().starts_with(request.as_bytes())
    }
}

parameter_payload!(
    x02_FreezeFrameRequest,
    ObdServiceRequest,
    x02_FreezeFrame,
    false,
    |data| data.len() == 2
);
parameter_payload!(
    x02_FreezeFrameResponse,
    ObdServiceResponse,
    x02_FreezeFrame,
    true,
    |data| !data.is_empty()
);
