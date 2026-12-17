use commkit::Instant;
use commkit_diag::{DiagnosticChannel, ExchangeError, ExchangeOutcome};

use crate::message::{ResponseEnvelope, classify_response};
use crate::{ObdClient, ObdClientEvent, ObdNrc, ObdService};

pub type ObdOutcome<T, E> = ExchangeOutcome<ObdResponse<T>, E>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObdResponse<T> {
    Positive(T),
    Negative(ObdNrc),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObdStartError<E> {
    Busy,
    Encode(ObdNrc),
    Transport(E),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObdExchangeEvent<'a, T, M, E> {
    Waiting,
    ResponsePending,
    Unmatched { metadata: M, payload: &'a [u8] },
    Complete(ObdOutcome<T, E>),
}

/// An in-flight typed exchange. The request remains available to validate response echoes.
pub struct ObdExchange<'c, 'r, S: ObdService, M> {
    client: &'c mut ObdClient,
    request: S::Request<'r>,
    expected: M,
}

impl ObdClient {
    /// Starts an exchange on a message channel. Use the response route provided by the
    /// transport adapter as `expected` to avoid consuming frames from other peers.
    pub fn start<'c, 'r, S: ObdService, C: DiagnosticChannel>(
        &'c mut self,
        now: Instant,
        request: S::Request<'r>,
        channel: &mut C,
        destination: &C::TxMetadata,
        expected: C::RxMetadata,
        tx: &mut [u8],
    ) -> Result<ObdExchange<'c, 'r, S, C::RxMetadata>, ObdStartError<C::Error>> {
        if self.is_busy() {
            return Err(ObdStartError::Busy);
        }
        let len = S::request_to(&request, tx).map_err(ObdStartError::Encode)?;
        let pdu = tx
            .get(..len)
            .ok_or(ObdStartError::Encode(ObdNrc::RESPONSE_TOO_LONG))?;
        channel
            .send(destination, pdu)
            .map_err(ObdStartError::Transport)?;
        self.begin(now, S::SID);
        Ok(ObdExchange {
            client: self,
            request,
            expected,
        })
    }
}

impl<S: ObdService, M: PartialEq> ObdExchange<'_, '_, S, M> {
    /// Returns one terminal event, then `None` on subsequent polls. The response
    /// borrows the caller's receive buffer.
    pub fn poll<'a, C: DiagnosticChannel<RxMetadata = M>>(
        &mut self,
        now: Instant,
        channel: &mut C,
        rx: &'a mut [u8],
    ) -> Option<ObdExchangeEvent<'a, S::Response<'a>, M, C::Error>> {
        self.poll_with_matcher(now, channel, rx, |_, _| true)
    }

    /// Adds application/schema-dependent checks after the service's standard
    /// echo checks (for example all records of a multi-PID response).
    pub fn poll_with_matcher<'a, C: DiagnosticChannel<RxMetadata = M>>(
        &mut self,
        now: Instant,
        channel: &mut C,
        rx: &'a mut [u8],
        matches: impl FnOnce(&S::Request<'_>, &S::Response<'a>) -> bool,
    ) -> Option<ObdExchangeEvent<'a, S::Response<'a>, M, C::Error>> {
        use ObdExchangeEvent as Event;
        if !self.client.is_busy() {
            return None;
        }
        if self.client.awaiting_tx() {
            match channel.poll_transmit(now) {
                Ok(Some(at)) => {
                    if self.client.request_tx_done(at).is_some() {
                        return Some(Event::Complete(Err(ExchangeError::TimedOut)));
                    }
                }
                Ok(None) => {}
                Err(error) => {
                    self.client.cancel();
                    return Some(Event::Complete(Err(ExchangeError::Transport(error))));
                }
            }
        }
        if self.client.timeout_event(now).is_some() {
            return Some(Event::Complete(Err(ExchangeError::TimedOut)));
        }
        if self.client.awaiting_tx() {
            return Some(Event::Waiting);
        }
        let message = match channel.poll_receive(rx) {
            Ok(Some(message)) => message,
            Ok(None) => return Some(Event::Waiting),
            Err(error) => {
                self.client.cancel();
                return Some(Event::Complete(Err(ExchangeError::Transport(error))));
            }
        };
        let Some(pdu) = rx.get(..message.len) else {
            self.client.cancel();
            return Some(Event::Complete(Err(ExchangeError::InvalidResponse)));
        };
        let envelope = classify_response(S::SID, pdu);
        if message.metadata != self.expected || matches!(envelope, ResponseEnvelope::Unmatched) {
            return Some(Event::Unmatched {
                metadata: message.metadata,
                payload: pdu,
            });
        }
        if matches!(envelope, ResponseEnvelope::Positive(_)) {
            let Ok(decoded) = S::response_from(pdu) else {
                self.client.cancel();
                return Some(Event::Complete(Err(ExchangeError::InvalidResponse)));
            };
            if !S::matches_response(&self.request, &decoded) {
                return Some(Event::Unmatched {
                    metadata: message.metadata,
                    payload: pdu,
                });
            }
            if !matches(&self.request, &decoded) {
                self.client.cancel();
                return Some(Event::Complete(Err(ExchangeError::InvalidResponse)));
            }
            self.client.cancel();
            return Some(Event::Complete(Ok(ObdResponse::Positive(decoded))));
        }
        match self.client.handle_envelope(now, S::SID, envelope) {
            ObdClientEvent::ResponsePending { .. } => Some(Event::ResponsePending),
            ObdClientEvent::Negative { nrc, .. } => {
                Some(Event::Complete(Ok(ObdResponse::Negative(nrc))))
            }
            _ => {
                self.client.cancel();
                Some(Event::Complete(Err(ExchangeError::InvalidResponse)))
            }
        }
    }
}

impl<S: ObdService, M> Drop for ObdExchange<'_, '_, S, M> {
    fn drop(&mut self) {
        if self.client.is_busy() {
            self.client.cancel();
        }
    }
}
