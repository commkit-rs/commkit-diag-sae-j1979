use crate::ObdEncodeFn;
use crate::services::x7F_NegativeResponse;
use crate::{OBD_PROTOCOL_POSITIVE_RESPONSE_SID_OFFSET, ObdNrc, ObdService};

/// Called synchronously with a writer for a complete PDU (including the SID).
/// Invoke that writer on your TX buffer, then enqueue the initialized prefix.
pub type ObdSendFn<'s> = dyn FnMut(&ObdEncodeFn<'_>) -> Result<(), ObdNrc> + 's;
pub type ObdServerTable<'t, C, Caller> = [&'t (dyn ObdServerEntry<C, Caller> + Sync)];

pub struct ObdRequestContext<'a, Caller> {
    pub caller: &'a Caller,
    pub functional: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandlerResult<R> {
    Positive(R),
    Negative(ObdNrc),
    /// Application owns any later response, timing, and operation state.
    NoResponse,
}
pub trait ObdRequestHandler<C, Caller> {
    type Service: ObdService;
    fn request_precheck(
        &self,
        _ctx: &C,
        _request: &ObdRequestContext<'_, Caller>,
    ) -> Result<(), ObdNrc> {
        Ok(())
    }
    fn request_handle<'c>(
        &self,
        ctx: &'c mut C,
        source: &ObdRequestContext<'_, Caller>,
        request: <Self::Service as ObdService>::Request<'_>,
    ) -> HandlerResult<<Self::Service as ObdService>::Response<'c>>;
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DispatchResult {
    PositiveSent,
    Negative(ObdNrc),
    NoResponse,
}
pub trait ObdServerEntry<C, Caller> {
    fn sid(&self) -> u8;
    fn precheck(&self, ctx: &C, source: &ObdRequestContext<'_, Caller>) -> Result<(), ObdNrc>;
    fn dispatch(
        &self,
        ctx: &mut C,
        source: &ObdRequestContext<'_, Caller>,
        payload: &[u8],
        send: &mut ObdSendFn<'_>,
    ) -> Result<DispatchResult, ObdNrc>;
}
impl<C, Caller, H: ObdRequestHandler<C, Caller>> ObdServerEntry<C, Caller> for H {
    fn sid(&self) -> u8 {
        H::Service::SID
    }
    fn precheck(&self, ctx: &C, source: &ObdRequestContext<'_, Caller>) -> Result<(), ObdNrc> {
        self.request_precheck(ctx, source)
    }
    fn dispatch(
        &self,
        ctx: &mut C,
        source: &ObdRequestContext<'_, Caller>,
        payload: &[u8],
        send: &mut ObdSendFn<'_>,
    ) -> Result<DispatchResult, ObdNrc> {
        let request = match <H::Service as ObdService>::Request::try_from(payload) {
            Ok(request) => request,
            Err(nrc) => return Ok(DispatchResult::Negative(nrc)),
        };
        match self.request_handle(ctx, source, request) {
            HandlerResult::Positive(response) => {
                send(&|out| H::Service::response_to(&response, out))?;
                Ok(DispatchResult::PositiveSent)
            }
            HandlerResult::Negative(nrc) => Ok(DispatchResult::Negative(nrc)),
            HandlerResult::NoResponse => Ok(DispatchResult::NoResponse),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObdServerOutcome {
    Ignored,
    PositiveSent,
    NegativeSent(ObdNrc),
    NegativeSuppressed(ObdNrc),
    NoResponse,
}

/// Stateless dispatch to registered OBD-II mode handlers.
pub struct ObdServer<'t, C, Caller> {
    table: &'t ObdServerTable<'t, C, Caller>,
}
impl<'t, C, Caller> ObdServer<'t, C, Caller> {
    pub const fn new(table: &'t ObdServerTable<'t, C, Caller>) -> Self {
        Self { table }
    }
    pub fn handle_request<F>(
        &self,
        ctx: &mut C,
        request: &[u8],
        caller: &Caller,
        functional: bool,
        send: &mut F,
    ) -> Result<ObdServerOutcome, ObdNrc>
    where
        F: FnMut(&ObdEncodeFn<'_>) -> Result<(), ObdNrc>,
    {
        let Some((&sid, payload)) = request.split_first() else {
            return Ok(ObdServerOutcome::Ignored);
        };
        let Some(entry) = self.table.iter().find(|entry| entry.sid() == sid) else {
            return finish_negative(sid, ObdNrc::SERVICE_NOT_SUPPORTED, functional, send);
        };
        let source = ObdRequestContext { caller, functional };
        if let Err(nrc) = entry.precheck(ctx, &source) {
            return finish_negative(sid, nrc, functional, send);
        }
        match entry.dispatch(ctx, &source, payload, send)? {
            DispatchResult::PositiveSent => Ok(ObdServerOutcome::PositiveSent),
            DispatchResult::NoResponse => Ok(ObdServerOutcome::NoResponse),
            DispatchResult::Negative(nrc) => finish_negative(sid, nrc, functional, send),
        }
    }
}
fn finish_negative<F>(
    sid: u8,
    nrc: ObdNrc,
    functional: bool,
    send: &mut F,
) -> Result<ObdServerOutcome, ObdNrc>
where
    F: FnMut(&ObdEncodeFn<'_>) -> Result<(), ObdNrc>,
{
    if functional && nrc.suppress_for_functional() {
        return Ok(ObdServerOutcome::NegativeSuppressed(nrc));
    }
    send(&|out| {
        crate::service::encode(
            x7F_NegativeResponse::SID,
            &|body| {
                let payload = x7F_NegativeResponse::new(sid, nrc);
                let encoded: crate::Encoded<'_> = (&payload, body).try_into()?;
                Ok(encoded.len())
            },
            out,
        )
    })?;
    Ok(ObdServerOutcome::NegativeSent(nrc))
}
pub const fn positive_response_sid(request_sid: u8) -> u8 {
    request_sid.wrapping_add(OBD_PROTOCOL_POSITIVE_RESPONSE_SID_OFFSET)
}
