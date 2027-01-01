//! Multi-target emitters driven by [`foundation_codegen::ServiceSurfaceIr`].
//!
//! Emits OpenAPI 3.1/3.2 documents, TypeScript clients, pure JavaScript ES
//! modules with JSDoc annotations, and typed Rust clients from one validated IR.

pub mod javascript;
pub mod openapi;
pub mod rust;
pub mod typescript;

use std::collections::BTreeMap;

use derive_more::{Display, Error};
use foundation_codegen::{ServiceSurfaceIr, SurfaceIrError};

pub use javascript::{emit_javascript_client, JsClientConfig};
pub use openapi::{emit_openapi, OpenApiInfo, OpenApiVersion};
pub use rust::{emit_rust_client, RustClientConfig};
pub use typescript::{emit_typescript_client, TsClientConfig};

/// Error returned while validating or emitting artifacts from a [`ServiceSurfaceIr`].
#[derive(Debug, Display, Error)]
pub enum SurfaceEmitError {
    /// The input IR failed validation before emission.
    #[display("surface IR validation failed: {_0}")]
    InvalidIr(#[error(source)] SurfaceIrError),
}

impl From<SurfaceIrError> for SurfaceEmitError {
    fn from(err: SurfaceIrError) -> Self {
        Self::InvalidIr(err)
    }
}

/// Convert a `snake_case` or `kebab-case` identifier into `camelCase`.
pub(crate) fn to_camel_case(input: &str) -> String {
    let mut out = String::new();
    let mut capitalize_next = false;
    for (idx, ch) in input.chars().enumerate() {
        if ch == '_' || ch == '-' || ch == '/' {
            capitalize_next = true;
            continue;
        }
        if idx == 0 {
            out.push(ch.to_ascii_lowercase());
            capitalize_next = false;
        } else if capitalize_next {
            out.push(ch.to_ascii_uppercase());
            capitalize_next = false;
        } else {
            out.push(ch);
        }
    }
    if out.is_empty() {
        "call".to_string()
    } else {
        out
    }
}

/// Convert an identifier into `snake_case`.
pub(crate) fn to_snake_case(input: &str) -> String {
    let mut out = String::new();
    for (idx, ch) in input.chars().enumerate() {
        if ch == '-' || ch == '/' || ch == '.' {
            out.push('_');
        } else if ch.is_uppercase() {
            if idx > 0 && !out.ends_with('_') {
                out.push('_');
            }
            out.push(ch.to_ascii_lowercase());
        } else {
            out.push(ch);
        }
    }
    if out.is_empty() {
        "call".to_string()
    } else {
        out
    }
}

/// Write a map of relative file paths and contents into `output_dir`.
///
/// # Errors
/// Returns an I/O error if directory creation or file writing fails.
pub fn write_emitted_files(
    output_dir: &std::path::Path,
    files: &BTreeMap<String, String>,
) -> std::io::Result<usize> {
    std::fs::create_dir_all(output_dir)?;
    for (rel_path, contents) in files {
        let full_path = output_dir.join(rel_path);
        if let Some(parent) = full_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&full_path, contents)?;
    }
    Ok(files.len())
}

/// Convenience helper validating `ir` before emitting any target.
pub(crate) fn validate_ir(ir: &ServiceSurfaceIr) -> Result<(), SurfaceEmitError> {
    ir.validate()?;
    Ok(())
}
