use crate::{ObdService, ObdSid};

#[allow(non_camel_case_types)]
pub struct x06_OnBoardMonitors;
impl ObdService for x06_OnBoardMonitors {
    crate::service::service_conversions!();
    const SID: u8 = ObdSid::ON_BOARD_MONITORS.raw();
    type Request<'a> = x06_OnBoardMonitorsRequest<'a>;
    type Response<'a> = x06_OnBoardMonitorsResponse<'a>;
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool {
        response
            .parameters()
            .records()
            .all(|p| p.id == request.as_bytes()[0])
    }
}

parameter_payload!(
    x06_OnBoardMonitorsRequest,
    ObdServiceRequest,
    x06_OnBoardMonitors,
    false,
    |data| data.len() == 1
);
parameter_payload!(
    x06_OnBoardMonitorsResponse,
    ObdServiceResponse,
    x06_OnBoardMonitors,
    true,
    |data| !data.is_empty()
);
