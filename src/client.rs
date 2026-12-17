use crate::ObdEncodeFn;
use crate::message::{ResponseEnvelope, classify_response};
use crate::{ObdNrc, ObdService};
use commkit::{Duration, Instant};
use commkit_diag::Deadline;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObdClientConfig {
    pub p2_client: Duration,
    pub p2_star_client: Duration,
    /// Bounded wait for request transmission, separate from P2.
    pub tx_timeout: Duration,
}
impl Default for ObdClientConfig {
    fn default() -> Self {
        Self {
            p2_client: Duration::from_ticks(150_000),
            p2_star_client: Duration::from_ticks(5_500_000),
            tx_timeout: Duration::from_ticks(30_000_000),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObdClientError {
    Busy,
    Send(ObdNrc),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObdClientEvent<'a> {
    Ignored,
    ResponsePending { request_sid: u8 },
    Positive { request_sid: u8, payload: &'a [u8] },
    Negative { request_sid: u8, nrc: ObdNrc },
    InvalidResponse { request_sid: u8 },
    Timeout { request_sid: u8 },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct OutstandingRequest {
    request_sid: u8,
    deadline: Deadline<Instant>,
    awaiting_tx: bool,
}
pub struct ObdClient {
    pub config: ObdClientConfig,
    outstanding: Option<OutstandingRequest>,
}
impl ObdClient {
    pub const fn new(config: ObdClientConfig) -> Self {
        Self {
            config,
            outstanding: None,
        }
    }
    pub const fn outstanding_request_sid(&self) -> Option<u8> {
        match self.outstanding {
            Some(request) => Some(request.request_sid),
            None => None,
        }
    }
    pub const fn is_busy(&self) -> bool {
        self.outstanding.is_some()
    }
    pub fn cancel(&mut self) {
        self.outstanding = None;
    }

    /// Call request_tx_done on physical completion. Use start for typed echo validation.
    pub fn send_request<'r, S: ObdService, F>(
        &mut self,
        now: Instant,
        request: &S::Request<'r>,
        send: &mut F,
    ) -> Result<(), ObdClientError>
    where
        F: FnMut(&ObdEncodeFn<'_>) -> Result<(), ObdNrc>,
    {
        if self.is_busy() {
            return Err(ObdClientError::Busy);
        }
        send(&|out| S::request_to(request, out)).map_err(ObdClientError::Send)?;
        self.begin(now, S::SID);
        Ok(())
    }
    pub(crate) fn begin(&mut self, now: Instant, sid: u8) {
        self.outstanding = Some(OutstandingRequest {
            request_sid: sid,
            deadline: Deadline::after(now, self.config.tx_timeout),
            awaiting_tx: true,
        });
    }
    pub(crate) fn awaiting_tx(&self) -> bool {
        self.outstanding.is_some_and(|r| r.awaiting_tx)
    }
    /// Returns a terminal timeout if the completion arrived after the TX deadline.
    pub fn request_tx_done(&mut self, at: Instant) -> Option<ObdClientEvent<'static>> {
        if !self.awaiting_tx() {
            return None;
        }
        if let Some(event) = self.timeout_event(at) {
            return Some(event);
        }
        if let Some(request) = self.outstanding.as_mut() {
            request.awaiting_tx = false;
            request.deadline = Deadline::after(at, self.config.p2_client);
        }
        None
    }
    pub(crate) fn timeout_event(&mut self, now: Instant) -> Option<ObdClientEvent<'static>> {
        let request = self.outstanding?;
        if !request.deadline.elapsed(now) {
            return None;
        }
        self.cancel();
        Some(ObdClientEvent::Timeout {
            request_sid: request.request_sid,
        })
    }
    pub fn handle_response<'a>(&mut self, now: Instant, response: &'a [u8]) -> ObdClientEvent<'a> {
        if let Some(event) = self.timeout_event(now) {
            return event;
        }
        let Some(request) = self.outstanding else {
            return ObdClientEvent::Ignored;
        };
        if request.awaiting_tx {
            return ObdClientEvent::Ignored;
        }
        self.handle_envelope(
            now,
            request.request_sid,
            classify_response(request.request_sid, response),
        )
    }
    pub(crate) fn handle_envelope<'a>(
        &mut self,
        now: Instant,
        sid: u8,
        envelope: ResponseEnvelope<'a>,
    ) -> ObdClientEvent<'a> {
        match envelope {
            ResponseEnvelope::Negative(nrc) if nrc.is_response_pending() => {
                if let Some(request) = self.outstanding.as_mut() {
                    request.deadline = Deadline::after(now, self.config.p2_star_client);
                }
                ObdClientEvent::ResponsePending { request_sid: sid }
            }
            ResponseEnvelope::Negative(nrc) => {
                self.cancel();
                ObdClientEvent::Negative {
                    request_sid: sid,
                    nrc,
                }
            }
            ResponseEnvelope::Positive(payload) => {
                self.cancel();
                ObdClientEvent::Positive {
                    request_sid: sid,
                    payload,
                }
            }
            ResponseEnvelope::Malformed => {
                self.cancel();
                ObdClientEvent::InvalidResponse { request_sid: sid }
            }
            ResponseEnvelope::Unmatched => ObdClientEvent::Ignored,
        }
    }
    pub fn poll(&mut self, now: Instant) -> Option<ObdClientEvent<'static>> {
        self.timeout_event(now)
    }
}
