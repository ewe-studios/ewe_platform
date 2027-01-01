//! Read the serialized upload from a Wrangler dry run.

use std::collections::BTreeSet;
use std::io::{self, SeekFrom};
use std::num::NonZeroUsize;
use std::path::Path;

use async_fs::{symlink_metadata, File, OpenOptions};
use futures_lite::future::yield_now;
use futures_lite::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt, BufReader};
use futures_lite::stream;
use multer::{Constraints, Field, Multipart, SizeLimit};
use serde::Deserialize;

use crate::deploy::{
    validate, Binding, DeployError, DeploymentPlan, PreparedWorkerBundle, PreparedWorkerModule,
    WorkerModuleKind,
};

/// Limits for the files and metadata in one Wrangler upload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WranglerOutputLimits {
    /// The largest complete multipart artifact. The default allows 128 mebibytes (MiB).
    pub max_artifact_bytes: u64,
    /// The largest module or source map. The default is Cloudflare's 64 MiB uncompressed limit.
    pub max_part_bytes: u64,
    /// The largest metadata part. The default is nginx's 1 MiB request body limit.
    pub max_metadata_bytes: u64,
    /// The most local module files to create. The default is 1,024 files.
    pub max_modules: usize,
    /// The read buffer size. The default is 8 kibibytes (KiB), as in `MultipartBody`.
    pub read_chunk_bytes: NonZeroUsize,
}

impl Default for WranglerOutputLimits {
    fn default() -> Self {
        Self {
            // The artifact has room for the uncompressed Worker and its source maps.
            max_artifact_bytes: 128 * 1024 * 1024,
            max_part_bytes: 64 * 1024 * 1024,
            max_metadata_bytes: 1024 * 1024,
            max_modules: 1024,
            read_chunk_bytes: NonZeroUsize::new(8 * 1024).unwrap_or(NonZeroUsize::MIN),
        }
    }
}

impl WranglerOutputLimits {
    /// Set the size limit of the complete artifact.
    #[must_use]
    pub fn with_max_artifact_bytes(mut self, bytes: u64) -> Self {
        self.max_artifact_bytes = bytes;
        self
    }

    /// Set the size limit of each part other than metadata.
    #[must_use]
    pub fn with_max_part_bytes(mut self, bytes: u64) -> Self {
        self.max_part_bytes = bytes;
        self
    }

    /// Set the size limit of the metadata part.
    #[must_use]
    pub fn with_max_metadata_bytes(mut self, bytes: u64) -> Self {
        self.max_metadata_bytes = bytes;
        self
    }

    /// Set the maximum count of local module files.
    #[must_use]
    pub fn with_max_modules(mut self, count: usize) -> Self {
        self.max_modules = count;
        self
    }

    /// Set the read buffer size.
    #[must_use]
    pub fn with_read_chunk_bytes(mut self, bytes: NonZeroUsize) -> Self {
        self.read_chunk_bytes = bytes;
        self
    }
}

/// Read a release Worker upload into a bundle without a project plan.
/// Each module is read from the archive and verified in the caller's private staging directory.
/// The caller sets `plan.worker.main` from the returned `main_module` before it deploys.
///
/// # Errors
/// Returns an error for malformed metadata, missing entry modules, invalid files, or exceeded limits.
pub async fn prepare_release_worker(
    artifact: &Path,
    module_dir: &Path,
    limits: WranglerOutputLimits,
) -> Result<PreparedWorkerBundle, DeployError> {
    stage_upload(artifact, module_dir, None, limits).await
}

/// Read a Wrangler `deploy --dry-run --outfile` artifact for an approved plan.
///
/// Set `plan.worker.main` to the expected upload name. Set its date and bindings before calling.
/// The caller supplies a fresh private `module_dir` and can discard it when an operation fails.
/// Each module uses a local file with a name that is independent of the bundle name.
///
/// # Errors
/// Returns an error for incompatible metadata, invalid modules, file failures, or exceeded limits.
pub async fn prepare_wrangler_output(
    artifact: &Path,
    module_dir: &Path,
    plan: &DeploymentPlan,
    limits: WranglerOutputLimits,
) -> Result<PreparedWorkerBundle, DeployError> {
    validate(plan)?;
    stage_upload(artifact, module_dir, Some(plan), limits).await
}

/// Check a release upload before catalog publication.
/// Each module is read from the archive and verified in the caller's private staging directory.
/// Project bindings and credentials are authorized separately by the deployment provider.
///
/// # Errors
/// Returns an error for malformed metadata, missing entry modules, invalid files, or exceeded limits.
pub async fn verify_wrangler_output(
    artifact: &Path,
    module_dir: &Path,
    limits: WranglerOutputLimits,
) -> Result<(), DeployError> {
    stage_upload(artifact, module_dir, None, limits)
        .await
        .map(|_| ())
}

async fn stage_upload(
    artifact: &Path,
    module_dir: &Path,
    plan: Option<&DeploymentPlan>,
    limits: WranglerOutputLimits,
) -> Result<PreparedWorkerBundle, DeployError> {
    let artifact_info = symlink_metadata(artifact)
        .await
        .map_err(|error| file_error(&error))?;
    if !artifact_info.is_file() || artifact_info.len() > limits.max_artifact_bytes {
        return Err(invalid(
            "worker.bundle",
            "the artifact must be a regular file within its size limit",
        ));
    }
    if !symlink_metadata(module_dir)
        .await
        .map_err(|error| file_error(&error))?
        .is_dir()
    {
        return Err(invalid(
            "worker.bundle",
            "the module directory must be a private staging directory",
        ));
    }

    let mut reader = BufReader::with_capacity(
        limits.read_chunk_bytes.get(),
        File::open(artifact)
            .await
            .map_err(|error| file_error(&error))?,
    );
    let boundary = read_boundary(&mut reader).await?;
    reader
        .seek(SeekFrom::Start(0))
        .await
        .map_err(|error| file_error(&error))?;
    let chunks = stream::try_unfold(reader, move |mut reader| async move {
        // Multer drains the ready chunks before it parses a field.
        // Give it a chance to consume each chunk, even when the file has more data ready.
        yield_now().await;
        let mut bytes = vec![0; limits.read_chunk_bytes.get()];
        let read = reader.read(&mut bytes).await?;
        bytes.truncate(read);
        Ok::<_, io::Error>((read != 0).then_some((bytes, reader)))
    });
    let constraints = Constraints::new().size_limit(
        SizeLimit::new()
            .whole_stream(limits.max_artifact_bytes)
            .per_field(limits.max_part_bytes)
            .for_field("metadata", limits.max_metadata_bytes),
    );
    let mut multipart = Multipart::with_constraints(chunks, boundary, constraints);
    let main_module = read_metadata(&mut multipart, plan).await?;
    let modules = stage_modules(&mut multipart, module_dir, limits.max_modules).await?;
    let bundle = PreparedWorkerBundle {
        main_module,
        modules,
    };
    if let Some(plan) = plan {
        bundle.validate(&plan.worker)?;
    } else {
        bundle.validate_files()?;
    }
    Ok(bundle)
}

async fn read_boundary(reader: &mut BufReader<File>) -> Result<String, DeployError> {
    // RFC 2046 limits the boundary to 70 bytes. Add the opening dashes and line ending.
    let mut line = [0; 74];
    for offset in 0..line.len() {
        match reader.read_exact(&mut line[offset..=offset]).await {
            Ok(()) => (),
            Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => break,
            Err(error) => return Err(file_error(&error)),
        }
        if line[offset] != b'\n' {
            continue;
        }
        if let Some(boundary) = line[..=offset]
            .strip_prefix(b"--")
            .and_then(|line| line.strip_suffix(b"\r\n"))
            .filter(|boundary| {
                !boundary.is_empty()
                    && boundary
                        .iter()
                        .all(|byte| byte.is_ascii_alphanumeric() || b"'()+_,-./:=?".contains(byte))
            })
        {
            return String::from_utf8(boundary.to_vec()).map_err(|_| {
                invalid("worker.bundle", "the opening multipart boundary is invalid")
            });
        }
        break;
    }
    Err(invalid(
        "worker.bundle",
        "the opening multipart boundary is invalid",
    ))
}

async fn read_metadata(
    multipart: &mut Multipart<'_>,
    plan: Option<&DeploymentPlan>,
) -> Result<String, DeployError> {
    let field = multipart
        .next_field()
        .await
        .map_err(|error| multipart_error(&error))?
        .filter(|field| field.name() == Some("metadata") && field.file_name().is_none())
        .ok_or_else(|| {
            invalid(
                "worker.bundle",
                "the first multipart field must contain metadata",
            )
        })?;
    let bytes = field
        .bytes()
        .await
        .map_err(|error| multipart_error(&error))?;
    let metadata = serde_json::from_slice::<WranglerMetadata>(&bytes).map_err(|_| {
        invalid(
            "worker.bundle",
            "the Wrangler metadata has invalid or unsupported fields",
        )
    })?;
    match plan {
        Some(plan) => metadata.validate(plan),
        None => Ok(metadata.main_module),
    }
}

async fn stage_modules(
    multipart: &mut Multipart<'_>,
    module_dir: &Path,
    max_modules: usize,
) -> Result<Vec<PreparedWorkerModule>, DeployError> {
    let mut modules = Vec::new();
    while let Some(mut field) = multipart
        .next_field()
        .await
        .map_err(|error| multipart_error(&error))?
    {
        let name = field
            .name()
            .filter(|name| field.file_name() == Some(*name))
            .ok_or_else(|| {
                invalid(
                    "worker.bundle",
                    "a module part must use the same name and file name",
                )
            })?
            .to_string();
        let content_type = field
            .content_type()
            .ok_or_else(|| invalid("worker.bundle", "a module must declare its media type"))?;
        let kind = match content_type.essence_str() {
            "application/javascript+module" => WorkerModuleKind::EsModule,
            "application/javascript" => WorkerModuleKind::CommonJs,
            "application/wasm" => WorkerModuleKind::Wasm,
            "text/plain" => WorkerModuleKind::Text,
            "application/octet-stream" => WorkerModuleKind::Data,
            "application/source-map" => {
                while field
                    .chunk()
                    .await
                    .map_err(|error| multipart_error(&error))?
                    .is_some()
                {}
                continue;
            }
            _ => {
                return Err(invalid(
                    "worker.bundle",
                    "a module has an unsupported media type",
                ));
            }
        };
        if modules.len() >= max_modules {
            return Err(invalid(
                "worker.bundle",
                "the bundle contains too many modules",
            ));
        }
        let path = module_dir.join(format!("module-{}", modules.len()));
        stage_module(&mut field, &path).await?;
        modules.push(PreparedWorkerModule { name, kind, path });
    }
    Ok(modules)
}

async fn stage_module(field: &mut Field<'_>, path: &Path) -> Result<(), DeployError> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .await
        .map_err(|error| file_error(&error))?;
    while let Some(bytes) = field
        .chunk()
        .await
        .map_err(|error| multipart_error(&error))?
    {
        file.write_all(&bytes)
            .await
            .map_err(|error| file_error(&error))?;
    }
    file.flush().await.map_err(|error| file_error(&error))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WranglerMetadata {
    main_module: String,
    compatibility_date: String,
    #[serde(default)]
    compatibility_flags: Vec<String>,
    #[serde(default)]
    keep_bindings: Vec<String>,
    bindings: Vec<WranglerBinding>,
    #[serde(default)]
    containers: Vec<WranglerContainer>,
    limits: Option<WranglerWorkerLimits>,
    code_update_strategy: Option<WranglerCodeUpdateStrategy>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WranglerContainer {
    name: String,
    class_name: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WranglerWorkerLimits {
    cpu_ms: u32,
}

#[derive(Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case", deny_unknown_fields)]
enum WranglerCodeUpdateStrategy {
    Deferred { max_delay: u32 },
    Immediate,
}

impl WranglerMetadata {
    fn validate(self, plan: &DeploymentPlan) -> Result<String, DeployError> {
        if plan.worker.main.to_str() != Some(self.main_module.as_str()) {
            return Err(invalid(
                "worker.main",
                "the Wrangler entry differs from the deployment plan",
            ));
        }
        if self.compatibility_date != plan.worker.compatibility_date {
            return Err(invalid(
                "worker.compatibility_date",
                "the Wrangler date differs from the deployment plan",
            ));
        }
        if !self.compatibility_flags.is_empty() {
            return Err(invalid(
                "worker.compatibility_flags",
                "the Wrangler flags differ from the deployment plan",
            ));
        }
        if self.limits.map(|limits| limits.cpu_ms) != plan.worker.cpu_ms {
            return Err(invalid(
                "worker.cpu_ms",
                "the Wrangler processor time limit differs from the deployment plan",
            ));
        }
        // Cloudflare defers Durable Object code updates for up to 300 seconds by default.
        if !matches!(
            self.code_update_strategy,
            None | Some(WranglerCodeUpdateStrategy::Deferred { max_delay: 300 })
        ) {
            return Err(invalid(
                "worker.code_update_strategy",
                "the Wrangler code update strategy differs from the Cloudflare default",
            ));
        }
        // Wrangler emits these defaults even for a project with no secrets.
        // The deployment plan supplies the secret names and their sources.
        if !self.keep_bindings.is_empty() && self.keep_bindings != ["secret_text", "secret_key"] {
            return Err(invalid(
                "worker.bindings",
                "the Wrangler metadata requests unsupported binding inheritance",
            ));
        }
        let mut containers = BTreeSet::new();
        for container in &self.containers {
            let matches_plan = plan.containers.iter().any(|approved| {
                approved.name == container.name && approved.class_name == container.class_name
            });
            if !matches_plan || !containers.insert(container.name.as_str()) {
                return Err(invalid(
                    "worker.containers",
                    "the Wrangler containers differ from the deployment plan",
                ));
            }
        }
        if containers.len() != plan.containers.len() {
            return Err(invalid(
                "worker.containers",
                "the Wrangler containers differ from the deployment plan",
            ));
        }
        let mut names = BTreeSet::new();
        for binding in self.bindings.into_iter().map(Binding::from) {
            if !plan.bindings.contains(&binding) || !names.insert(binding.name().to_string()) {
                return Err(invalid(
                    "worker.bindings",
                    "the Wrangler bindings differ from the deployment plan",
                ));
            }
        }
        if names.len() != plan.bindings.len() {
            return Err(invalid(
                "worker.bindings",
                "the Wrangler bindings differ from the deployment plan",
            ));
        }
        Ok(self.main_module)
    }
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
enum WranglerBinding {
    DurableObjectNamespace {
        name: String,
        class_name: String,
    },
    D1 {
        name: String,
        id: String,
    },
    KvNamespace {
        name: String,
        namespace_id: String,
    },
    R2Bucket {
        name: String,
        bucket_name: String,
    },
    Ai {
        name: String,
    },
    Service {
        name: String,
        service: String,
    },
    PlainText {
        name: String,
        text: String,
    },
    SendEmail {
        name: String,
        #[serde(default)]
        destination_address: Option<String>,
        #[serde(default)]
        allowed_destination_addresses: Option<Vec<String>>,
    },
}

impl From<WranglerBinding> for Binding {
    fn from(binding: WranglerBinding) -> Self {
        match binding {
            WranglerBinding::DurableObjectNamespace { name, class_name } => {
                Self::DurableObject { name, class_name }
            }
            WranglerBinding::D1 { name, id } => Self::D1 {
                name,
                database_id: id,
            },
            WranglerBinding::KvNamespace { name, namespace_id } => Self::Kv { name, namespace_id },
            WranglerBinding::R2Bucket { name, bucket_name } => Self::R2 { name, bucket_name },
            WranglerBinding::Ai { name } => Self::Ai { name },
            WranglerBinding::Service { name, service } => Self::Service { name, service },
            WranglerBinding::PlainText { name, text } => Self::PlainText { name, value: text },
            WranglerBinding::SendEmail {
                name,
                destination_address,
                allowed_destination_addresses,
            } => Self::SendEmail {
                name,
                destination_address,
                allowed_destination_addresses: allowed_destination_addresses.unwrap_or_default(),
            },
        }
    }
}

fn invalid(field: &str, reason: &str) -> DeployError {
    DeployError::InvalidPlan {
        field: field.to_string(),
        reason: reason.to_string(),
    }
}

fn file_error(error: &io::Error) -> DeployError {
    DeployError::Io {
        op: "stage Wrangler output".to_string(),
        message: error.to_string(),
    }
}

fn multipart_error(error: &multer::Error) -> DeployError {
    match error {
        multer::Error::StreamReadFailed(source) => DeployError::Io {
            op: "read Wrangler output".to_string(),
            message: source.to_string(),
        },
        multer::Error::FieldSizeExceeded { .. } | multer::Error::StreamSizeExceeded { .. } => {
            invalid(
                "worker.bundle",
                "the multipart artifact exceeds its size limit",
            )
        }
        _ => invalid(
            "worker.bundle",
            "the Wrangler multipart artifact is incomplete or invalid",
        ),
    }
}
