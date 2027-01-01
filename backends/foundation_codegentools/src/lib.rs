//! Code generation tooling for the ewe platform.

#[cfg(feature = "cli")]
pub mod cli;
/// The declaration a crate makes about what it generates — [`generate`], with
/// `check()` and `write()`. Callable from a `build.rs` (see the module docs for
/// which verb belongs there).
pub mod codegen;
pub mod schema_gen;
pub mod surface_emit;

pub use codegen::{
    cloudflare_wire_types, generate, selection_from_file, Codegen, CodegenError, CodegenReport,
};
pub use surface_emit::{
    emit_javascript_client, emit_openapi, emit_rust_client, emit_typescript_client, JsClientConfig,
    OpenApiInfo, OpenApiVersion, RustClientConfig, SurfaceEmitError, TsClientConfig,
};
