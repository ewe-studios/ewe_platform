pub mod cargo_toml;
pub mod crate_scanner;
pub mod error;
pub mod file_walker;
#[cfg(feature = "javascript")]
pub mod javascript;
pub mod module_path;
pub mod parser;
pub mod registry;
pub mod scanner;
pub mod surface_ir;
pub mod types;
pub mod visitor;
pub mod wasm;

pub use crate_scanner::{CrateScanner, RegistryExt};
pub use error::{CodegenError, Result};
pub use module_path::ModulePathResolver;
pub use registry::ScanRegistry;
pub use surface_ir::{
    scan_file, scan_source, scan_workspace, ConnectMethodSpec, ConnectServiceSpec,
    ConnectStreamKind, HttpRouteSpec, McpBindingSpec, McpToolSourceKind, McpToolSpec,
    PathParamSpec, QueryParamSpec, SchemaFieldSpec, SchemaKind, SchemaSpec, SchemaType,
    SchemaVariantSpec, ServiceSurfaceIr, SurfaceIrError,
};
pub use types::{AttributeValue, CrateMetadata, DerivedTarget, FoundItem, ItemKind, Location};
