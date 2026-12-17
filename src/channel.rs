use crate::ObdEncodeFn;
use crate::{ObdNrc, ObdSendFn, ObdServer, ObdServerOutcome, ObdServerTable};
use commkit_diag::DiagnosticChannel;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObdIoError<E> {
    Transport(E),
    LinkControl(commkit::LinkControlError),
    Encode(ObdNrc),
    InvalidMessageLength,
}

/// Stateless I/O adapter. The application retains any deferred reply route and
/// explicitly sends later replies through its channel.
pub struct ObdServerChannel<'t, C, Caller> {
    server: ObdServer<'t, C, Caller>,
    caller: Caller,
}
impl<'t, C, Caller> ObdServerChannel<'t, C, Caller> {
    pub const fn new(table: &'t ObdServerTable<'t, C, Caller>, caller: Caller) -> Self {
        Self {
            server: ObdServer::new(table),
            caller,
        }
    }
    pub fn caller(&self) -> &Caller {
        &self.caller
    }
    pub fn poll<D: DiagnosticChannel>(
        &self,
        ctx: &mut C,
        channel: &mut D,
        rx: &mut [u8],
        tx: &mut [u8],
        route: impl FnOnce(D::RxMetadata) -> Option<(D::TxMetadata, bool)>,
    ) -> Result<Option<ObdServerOutcome>, ObdIoError<D::Error>> {
        let Some(message) = channel.poll_receive(rx).map_err(ObdIoError::Transport)? else {
            return Ok(None);
        };
        let request = rx
            .get(..message.len)
            .ok_or(ObdIoError::InvalidMessageLength)?;
        let Some((destination, functional)) = route(message.metadata) else {
            return Ok(Some(ObdServerOutcome::Ignored));
        };
        let mut send_error = None;
        let mut send = |encode: &ObdEncodeFn<'_>| {
            let len = encode(tx)?;
            let pdu = tx.get(..len).ok_or(ObdNrc::RESPONSE_TOO_LONG)?;
            channel.send(&destination, pdu).map_err(|error| {
                send_error = Some(error);
                ObdNrc::GENERAL_REJECT
            })
        };
        let result = self.server.handle_request(
            ctx,
            request,
            &self.caller,
            functional,
            &mut (&mut send as &mut ObdSendFn<'_>),
        );
        match send_error {
            Some(error) => Err(ObdIoError::Transport(error)),
            None => result.map(Some).map_err(ObdIoError::Encode),
        }
    }
}
