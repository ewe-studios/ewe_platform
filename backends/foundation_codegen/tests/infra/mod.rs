//! Shared test infrastructure for `ServiceSurfaceIr` acceptance scenarios.

use std::path::Path;

use foundation_codegen::{scan_source, scan_workspace, ServiceSurfaceIr, SurfaceIrError};

/// Protocol boundary for scanning Rust sources into a unified service surface.
pub trait SurfaceScanProtocol {
    /// Scan an in-memory Rust source string.
    fn scan_rust_source(&mut self, source: &str) -> Result<ServiceSurfaceIr, SurfaceIrError>;

    /// Scan a workspace directory containing Rust source files.
    fn scan_workspace_dir(&mut self, root: &Path) -> Result<ServiceSurfaceIr, SurfaceIrError>;

    /// Validate a scanned surface intermediate representation.
    fn validate_ir(&mut self, ir: &ServiceSurfaceIr) -> Result<(), SurfaceIrError>;
}

/// Real protocol driver backed by `foundation_codegen::surface_ir`.
#[derive(Default)]
pub struct DirectSurfaceScanDriver;

impl SurfaceScanProtocol for DirectSurfaceScanDriver {
    fn scan_rust_source(&mut self, source: &str) -> Result<ServiceSurfaceIr, SurfaceIrError> {
        scan_source(source)
    }

    fn scan_workspace_dir(&mut self, root: &Path) -> Result<ServiceSurfaceIr, SurfaceIrError> {
        scan_workspace(root)
    }

    fn validate_ir(&mut self, ir: &ServiceSurfaceIr) -> Result<(), SurfaceIrError> {
        ir.validate()
    }
}
