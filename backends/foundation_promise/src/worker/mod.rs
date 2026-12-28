//! Cloudflare Workers and Durable Objects host (`wasm32` only).

/// Edge Worker router forwarding RPC and HTTP/JSON traffic to Durable Objects.
pub struct PromiseWorkerHost;

/// Authoritative coordinator Durable Object backed by `CfDoPromiseStore`.
pub struct PromiseCoordinatorDo;

/// Worker pool Durable Object polling and executing durable tasks.
pub struct PromiseWorkerDo;

/// `foundation_connectrpc::Transport` adapter over `worker::Stub`.
pub struct StubTransport;
