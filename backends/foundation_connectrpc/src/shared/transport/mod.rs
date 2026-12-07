//! Transport seam & streaming model (Decision 11) — the byte/frame seam that
//! decouples the three RPC protocols from every transport.
//!
//! Layering, end to end:
//! ```text
//! transport ⇄ BYTES (ByteSink/ByteSource) ⇄ protocol reader/writer tasks
//!           ⇄ FramePipes (Frame) ⇄ conn halves ⇄ typed facade ⇄ handler
//! ```
//!
//! See the sub-modules: [`frame`] (the `Frame`/`FramePipe` + async plumbing),
//! [`conn`] (the `HandlerConn`/`ClientConn` seam + pipe-backed impls),
//! [`facade`] (the typed `MessageSink`/`MessageSource`), [`capabilities`]
//! (capability matching), and [`transport`] (the client `Transport` trait).

pub mod base;
pub mod capabilities;
pub mod conn;
pub mod facade;
pub mod frame;
// H1 + WS ride `foundation_netio`'s platform-selecting client/websocket wrappers
// (F51/F52), so they are cross-platform. The native-only H2/H3 transports live in
// [`crate::native::transport`]. On wasm they need the fetch client, so a module
// built without `wasm-fetch` leaves them out (spec 88 feature 03, T7).
#[cfg(any(not(target_family = "wasm"), feature = "wasm-fetch"))]
pub mod h1;
pub mod platform;
pub mod wasm;
#[cfg(any(not(target_family = "wasm"), feature = "wasm-fetch"))]
pub mod ws;

pub use base::{
    body_stream_from_pipe, head_stream_from_pipe, BodyStream, ByteSink, ByteSource, HeadSource,
    HeadStream, OpenTransportFuture, SendBody, SendBodyFuture, Transport, TransportError,
    TransportStream,
};
pub use capabilities::{
    check_compatible, requirements, CallRequirements, ProtocolKind, TransportCapabilities,
};
pub(crate) use conn::HeadPublisher;
pub use conn::{
    ClientConn, ClientConnEnds, ClientReceiver, ClientSender, ConnReceiver, ConnSender,
    HandlerConn, HandlerConnEnds, PipeClientConn, PipeHandlerConn,
};
pub use facade::{FrameMiddleware, MessageSink, MessageSource, TypedMiddleware};
pub use frame::{
    copy_error, fail_stream, race, BoxFuture, Either, Frame, FramePipe, DEFAULT_PIPE_DEPTH,
};
