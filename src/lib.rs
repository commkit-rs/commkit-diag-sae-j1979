#![no_std]

mod channel;
mod client;
mod dtc;
mod encoding;
mod exchange;
mod message;
mod nrc;
mod parameter;
mod pid;
mod server;
mod service;
mod sid;

pub mod services;

pub use channel::{ObdIoError, ObdServerChannel};
pub use client::{ObdClient, ObdClientConfig, ObdClientError, ObdClientEvent};
pub use dtc::{ObdDtc, TroubleCodes};
pub use encoding::Encoded;
pub use exchange::{ObdExchange, ObdExchangeEvent, ObdOutcome, ObdResponse, ObdStartError};
pub use message::{ObdKind, ObdMessage, ObdPayload, ObdPdu};
pub use message::{ResponseEnvelope, classify_response};
pub use nrc::ObdNrc;
pub use parameter::{
    InfoRecords, MonitorResult, ObdValue, Parameter, ParameterName, Parameters, SupportedIds,
    VehicleInfo, parameter_ids,
};
pub use pid::{Pid, Readiness};
pub use server::{
    DispatchResult, HandlerResult, ObdRequestContext, ObdRequestHandler, ObdSendFn, ObdServer,
    ObdServerEntry, ObdServerOutcome, ObdServerTable, positive_response_sid,
};
pub use service::{ObdEncodeFn, ObdService, ObdServiceRequest, ObdServiceResponse};
pub use sid::ObdSid;

/// Service byte offset for positive acknowledgement
pub const OBD_PROTOCOL_POSITIVE_RESPONSE_SID_OFFSET: u8 = 0x40;
