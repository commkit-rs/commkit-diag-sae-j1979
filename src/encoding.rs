use commkit::ByteTransfer;

/// Encoded payload borrowing the caller's destination buffer.
///
/// Convert a payload and its destination with `(&payload, &mut buffer[..]).try_into()`.
/// This view excludes the SID; use `ObdService::request_to` / `response_to` for a full PDU.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Encoded<'a>(&'a [u8]);
impl<'a> Encoded<'a> {
    pub(crate) fn new(bytes: &'a [u8]) -> Self {
        Self(bytes)
    }
    pub fn as_bytes(&self) -> &'a [u8] {
        self.0
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
impl AsRef<[u8]> for Encoded<'_> {
    fn as_ref(&self) -> &[u8] {
        self.0
    }
}
impl ByteTransfer for Encoded<'_> {
    fn as_bytes(&self) -> &[u8] {
        self.0
    }
}
