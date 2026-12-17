use crate::{ObdService, ObdSid};

#[allow(non_camel_case_types)]
pub struct x09_VehicleInformation;
impl ObdService for x09_VehicleInformation {
    crate::service::service_conversions!();
    const SID: u8 = ObdSid::VEHICLE_INFORMATION.raw();
    type Request<'a> = x09_VehicleInformationRequest<'a>;
    type Response<'a> = x09_VehicleInformationResponse<'a>;
    fn matches_response(request: &Self::Request<'_>, response: &Self::Response<'_>) -> bool {
        request.as_bytes()[0] == response.as_bytes()[0]
    }
}

parameter_payload!(
    x09_VehicleInformationRequest,
    ObdServiceRequest,
    x09_VehicleInformation,
    false,
    |data| data.len() == 1
);
parameter_payload!(
    x09_VehicleInformationResponse,
    ObdServiceResponse,
    x09_VehicleInformation,
    true,
    |data| !data.is_empty()
);
