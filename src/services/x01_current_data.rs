use crate::{ObdService, ObdSid};

#[allow(non_camel_case_types)]
pub struct x01_CurrentData;
impl ObdService for x01_CurrentData {
    crate::service::service_conversions!();
    const SID: u8 = ObdSid::CURRENT_DATA.raw();
    type Request<'a> = x01_CurrentDataRequest<'a>;
    type Response<'a> = x01_CurrentDataResponse<'a>;
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool {
        request
            .as_bytes()
            .iter()
            .copied()
            .eq(response.parameters().records().map(|r| r.id))
    }
}

parameter_payload!(
    x01_CurrentDataRequest,
    ObdServiceRequest,
    x01_CurrentData,
    false,
    |data| (1..=6).contains(&data.len())
);
parameter_payload!(
    x01_CurrentDataResponse,
    ObdServiceResponse,
    x01_CurrentData,
    true,
    |data| !data.is_empty()
);
