//! File-backed modules from a completed Worker build.

use std::collections::BTreeSet;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use super::{DeployError, WorkerDeployment};

/// The module format that Cloudflare uses to load a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkerModuleKind {
    /// An ECMAScript module.
    EsModule,
    /// A `CommonJS` module.
    CommonJs,
    /// A WebAssembly module.
    Wasm,
    /// A text module.
    Text,
    /// A binary data module.
    Data,
}

impl WorkerModuleKind {
    /// The media type used for this module in the publication request.
    #[must_use]
    pub fn content_type(self) -> &'static str {
        match self {
            Self::EsModule => "application/javascript+module",
            Self::CommonJs => "application/javascript",
            Self::Wasm => "application/wasm",
            Self::Text => "text/plain",
            Self::Data => "application/octet-stream",
        }
    }
}

/// One named module in the output of a Worker build.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreparedWorkerModule {
    /// The module name in imports and in the upload.
    pub name: String,
    /// The module format declared by the build.
    pub kind: WorkerModuleKind,
    /// The path to a regular file. Keep the file stable through publication.
    pub path: PathBuf,
}

/// The explicit entry and module list from a completed Worker build.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreparedWorkerBundle {
    /// The exact name of the entry module in `modules`.
    pub main_module: String,
    /// The modules to publish.
    pub modules: Vec<PreparedWorkerModule>,
}

impl PreparedWorkerBundle {
    pub(crate) fn validate(&self, worker: &WorkerDeployment) -> Result<(), DeployError> {
        if worker.main != Path::new(&self.main_module) {
            return Err(invalid("the entry module differs from the plan"));
        }
        self.validate_files()
    }

    pub(super) fn validate_files(&self) -> Result<(), DeployError> {
        if !self.modules.iter().any(|module| {
            module.name == self.main_module && module.kind == WorkerModuleKind::EsModule
        }) {
            return Err(invalid(
                "the bundle must contain its ECMAScript entry module",
            ));
        }

        let file_error = |error: std::io::Error| DeployError::Io {
            op: "read a prepared Worker module".to_string(),
            message: error.to_string(),
        };
        let mut names = BTreeSet::new();
        for module in &self.modules {
            let relative_name = module.name.strip_prefix("./").unwrap_or(&module.name);
            if relative_name == "metadata"
                || relative_name.split('/').any(|component| {
                    matches!(component, "" | "." | "..")
                        || !component
                            .bytes()
                            .all(|byte| byte.is_ascii_alphanumeric() || b"._-@+".contains(&byte))
                })
            {
                return Err(invalid("a module has an invalid name"));
            }
            if !names.insert(relative_name) {
                return Err(invalid("a module name occurs more than once"));
            }
            let metadata = module.path.symlink_metadata().map_err(file_error)?;
            if !metadata.is_file() {
                return Err(invalid("each module must use a regular file"));
            }
            if module.kind == WorkerModuleKind::Wasm {
                let mut header = [0; 8];
                let mut file = File::open(&module.path).map_err(file_error)?;
                match file.read_exact(&mut header) {
                    Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => {
                        return Err(invalid("a WebAssembly module has an incomplete header"));
                    }
                    result => result.map_err(file_error)?,
                }
                if header != *b"\0asm\x01\0\0\0" {
                    return Err(invalid("a WebAssembly module has an invalid header"));
                }
            }
        }
        Ok(())
    }
}

fn invalid(reason: &str) -> DeployError {
    DeployError::InvalidPlan {
        field: "worker.modules".to_string(),
        reason: reason.to_string(),
    }
}
