use crate::{ObdService, ObdSid};

#[allow(non_camel_case_types)]
pub struct x05_OxygenSensorTests;
impl ObdService for x05_OxygenSensorTests {
    crate::service::service_conversions!();
    const SID: u8 = ObdSid::OXYGEN_SENSOR_TESTS.raw();
    type Request<'a> = x05_OxygenSensorTestsRequest<'a>;
    type Response<'a> = x05_OxygenSensorTestsResponse<'a>;
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool {
        request.as_bytes()[0] == response.as_bytes()[0]
    }
}

parameter_payload!(
    x05_OxygenSensorTestsRequest,
    ObdServiceRequest,
    x05_OxygenSensorTests,
    false,
    |data| (1..=2).contains(&data.len())
);
parameter_payload!(
    x05_OxygenSensorTestsResponse,
    ObdServiceResponse,
    x05_OxygenSensorTests,
    true,
    |data| !data.is_empty()
);
