//! `mda serve`: JSON-RPC 2.0 over stdio, one JSON object per line. stdout is the protocol, so
//! everything is written through the single `out` writer and flushed per message; frames are
//! logged at `trace` only (they carry params, which may be secrets).

pub mod codec;
mod framing;
pub mod session;

pub use framing::MAX_LINE_BYTES;

use std::io::{BufRead, Write};

use codec::{Frame, FrameCodec};
use mda_ops::client::EngineClient;
use session::RpcSession;

/// Pattern: Adapter (stdio NDJSON frames to the engine client port: `FrameCodec` reads and writes
/// lines, `RpcSession` turns each frame into at most one reply). stdout is the protocol, so every
/// reply goes through the codec's one flushed write; frame traces go to the `log` facade (stderr).
///
/// # Examples
///
/// ```
/// use mda::serve::ServeAdapter;
/// struct Echo;
/// impl mda_ops::client::EngineClient for Echo {
///     fn call(&self, _: &str, p: serde_json::Value) -> Result<serde_json::Value, mda_ops::OpError> {
///         Ok(p)
///     }
/// }
/// let mut out = Vec::new();
/// let input = b"{\"id\":1,\"method\":\"initialize\",\"params\":{\"protocol\":\"3.0\"}}\n";
/// ServeAdapter::new(&Echo).run(&input[..], &mut out).unwrap();
/// assert!(String::from_utf8(out).unwrap().contains("\"protocol\""));
/// ```
pub struct ServeAdapter<'a> {
    codec: FrameCodec,
    session: RpcSession<'a>,
}

impl<'a> ServeAdapter<'a> {
    /// An adapter dispatching every request through `client`.
    pub fn new(client: &'a dyn EngineClient) -> Self {
        Self {
            codec: FrameCodec,
            session: RpcSession::new(client),
        }
    }

    /// Serve frames from `input`, one reply line per request to `out`, until EOF.
    pub fn run(&mut self, mut input: impl BufRead, mut out: impl Write) -> std::io::Result<()> {
        loop {
            let reply = match self.codec.read(&mut input)? {
                Frame::Eof => return Ok(()),
                Frame::Empty => None,
                Frame::TooLong => Some(self.session.too_long()),
                Frame::Text(t) => {
                    log::trace!("serve in: {}", String::from_utf8_lossy(&t));
                    self.session.handle(&t)
                }
            };
            if let Some(r) = reply {
                log::trace!("serve out: {r}");
                self.codec.write(&mut out, &r)?;
            }
        }
    }
}

/// Serve over an already-built client (the composition root's), until EOF.
///
/// # Examples
///
/// ```
/// let fx = mda_ops::testing::Fixture::new(None);
/// let caller = mda_ops::executor::Caller { front: mda_ops::executor::FrontEnd::Serve, allow_write: true };
/// let c = fx.client(caller);
/// let mut out = Vec::new();
/// let input = b"{\"id\":1,\"method\":\"initialize\",\"params\":{\"protocol\":\"3.0\"}}\n";
/// mda::serve::run_with(&c, &input[..], &mut out).unwrap();
/// assert!(String::from_utf8(out).unwrap().contains("\"protocol\":\"3.0\""));
/// ```
pub fn run_with(
    client: &dyn EngineClient,
    input: impl BufRead,
    out: impl Write,
) -> std::io::Result<()> {
    ServeAdapter::new(client).run(input, out)
}
