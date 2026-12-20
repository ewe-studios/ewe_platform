use foundation_tasks::{OutputStream, ProcessCommand, TaskContext, TaskEnv, TaskError, TaskOutput};
use futures_util::future::BoxFuture;
use std::{
    io,
    sync::{Arc, Mutex},
};

struct Query {
    stdout: Mutex<Vec<u8>>,
    forward: Arc<dyn TaskOutput>,
    limit: usize,
}

impl TaskOutput for Query {
    fn write<'a>(&'a self, stream: OutputStream, bytes: &'a [u8]) -> BoxFuture<'a, io::Result<()>> {
        Box::pin(async move {
            if stream == OutputStream::Stderr {
                return self.forward.write(stream, bytes).await;
            }
            let mut stdout = self
                .stdout
                .lock()
                .map_err(|_| io::Error::other("Query buffer is unavailable"))?;
            if bytes.len() > self.limit.saturating_sub(stdout.len()) {
                return Err(io::Error::other("Command output exceeds the query limit"));
            }
            stdout.extend_from_slice(bytes);
            Ok(())
        })
    }

    fn flush(&self) -> BoxFuture<'_, io::Result<()>> {
        self.forward.flush()
    }
}

/// Read bounded standard output from a successful command.
///
/// # Errors
/// Returns process failures and output limit errors.
pub async fn query(ctx: &TaskContext, command: ProcessCommand) -> Result<Vec<u8>, TaskError> {
    let (result, bytes) = query_status(ctx, command).await?;
    result?;
    Ok(bytes)
}

pub(super) async fn query_status(
    ctx: &TaskContext,
    command: ProcessCommand,
) -> Result<(Result<(), TaskError>, Vec<u8>), TaskError> {
    let env = ctx.require::<super::NativeBuildEnv>()?;
    query_limit(ctx, command, env.query_bytes).await
}

/// Read a bounded device report.
///
/// # Errors
/// Returns process failures and device report limit errors.
pub async fn device_query(
    ctx: &TaskContext,
    command: ProcessCommand,
) -> Result<Vec<u8>, TaskError> {
    let env = ctx.require::<super::NativeBuildEnv>()?;
    let (result, data) = query_limit(ctx, command, env.device_query_bytes).await?;
    result?;
    Ok(data)
}

async fn query_limit(
    ctx: &TaskContext,
    command: ProcessCommand,
    limit: usize,
) -> Result<(Result<(), TaskError>, Vec<u8>), TaskError> {
    let output = Arc::new(Query {
        stdout: Mutex::default(),
        forward: ctx.require::<TaskEnv>()?.output.clone(),
        limit,
    });
    let result = ctx.exec_with_output(command, output.clone()).await;
    let mut bytes = output
        .stdout
        .lock()
        .map_err(|_| TaskError::operation("Query buffer is unavailable"))?;
    Ok((result, std::mem::take(&mut *bytes)))
}

struct MetadataOutput {
    chunks: async_channel::Sender<Vec<u8>>,
    forward: Arc<dyn TaskOutput>,
}

impl TaskOutput for MetadataOutput {
    fn write<'a>(&'a self, stream: OutputStream, bytes: &'a [u8]) -> BoxFuture<'a, io::Result<()>> {
        if stream == OutputStream::Stderr {
            return self.forward.write(stream, bytes);
        }
        Box::pin(async move {
            self.chunks
                .send(bytes.to_vec())
                .await
                .map_err(|_| io::Error::other("Cargo metadata reader stopped"))
        })
    }

    fn flush(&self) -> BoxFuture<'_, io::Result<()>> {
        self.forward.flush()
    }
}

struct MetadataReader {
    chunks: async_channel::Receiver<Vec<u8>>,
    current: io::Cursor<Vec<u8>>,
}

impl io::Read for MetadataReader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        while !buffer.is_empty() {
            let count = self.current.read(buffer)?;
            if count > 0 {
                return Ok(count);
            }
            let Ok(chunk) = self.chunks.recv_blocking() else {
                break;
            };
            self.current = io::Cursor::new(chunk);
        }
        Ok(0)
    }
}

// Cargo metadata describes the workspace. Its size is independent of the compiler message limit.
pub(super) async fn metadata_query<T: serde::de::DeserializeOwned + Send + 'static>(
    ctx: &TaskContext,
    command: ProcessCommand,
) -> Result<T, TaskError> {
    // Hand off one process chunk at a time. The parser skips unused fields as it reads.
    let (chunks, receiver) = async_channel::bounded(1);
    let output = Arc::new(MetadataOutput {
        chunks,
        forward: ctx.require::<TaskEnv>()?.output.clone(),
    });
    let parse = blocking::unblock(move || {
        let reader = MetadataReader {
            chunks: receiver,
            current: io::Cursor::default(),
        };
        serde_json::from_reader(io::BufReader::new(reader))
    });
    let (status, metadata) =
        futures_lite::future::zip(ctx.exec_with_output(command, output), parse).await;
    status?;
    metadata.map_err(TaskError::operation)
}

/// Serialize staging operations that use Cargo's shared executable aliases.
pub(super) async fn lock_cargo_artifacts(
    ctx: &TaskContext,
    directory: &std::path::Path,
) -> Result<std::fs::File, TaskError> {
    #[derive(serde::Deserialize)]
    struct Metadata {
        target_directory: std::path::PathBuf,
    }

    let command = ProcessCommand::new("cargo").current_dir(directory).args([
        "metadata",
        "--offline",
        "--no-deps",
        "--format-version",
        "1",
    ]);
    let metadata: Metadata = metadata_query(ctx, command).await?;
    lock_target_artifacts(metadata.target_directory).await
}

pub(super) async fn lock_target_artifacts(
    target_directory: std::path::PathBuf,
) -> Result<std::fs::File, TaskError> {
    blocking::unblock(move || {
        std::fs::create_dir_all(&target_directory)?;
        let file = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(target_directory.join(".ewe-native-artifacts.lock"))?;
        file.lock()?;
        Ok::<_, io::Error>(file)
    })
    .await
    .map_err(TaskError::operation)
}

struct Verification {
    forward: Arc<dyn TaskOutput>,
    state: Mutex<(usize, bool)>,
}

impl TaskOutput for Verification {
    fn write<'a>(&'a self, stream: OutputStream, bytes: &'a [u8]) -> BoxFuture<'a, io::Result<()>> {
        Box::pin(async move {
            self.forward.write(stream, bytes).await?;
            if stream == OutputStream::Stdout {
                let mut state = self
                    .state
                    .lock()
                    .map_err(|_| io::Error::other("Signature result is unavailable"))?;
                for byte in bytes {
                    match byte {
                        b'\n' => {
                            state.1 |= state.0 == Self::MARKER.len();
                            state.0 = 0;
                        }
                        b'\r' if state.0 == Self::MARKER.len() => {}
                        byte if Self::MARKER.get(state.0) == Some(byte) => state.0 += 1,
                        _ => state.0 = Self::MARKER.len() + 1,
                    }
                }
            }
            Ok(())
        })
    }

    fn flush(&self) -> BoxFuture<'_, io::Result<()>> {
        self.forward.flush()
    }
}

impl Verification {
    const MARKER: &'static [u8] = b"jar verified.";
}

pub(super) async fn verifies_signature(
    ctx: &TaskContext,
    command: ProcessCommand,
) -> Result<bool, TaskError> {
    let output = Arc::new(Verification {
        forward: ctx.require::<TaskEnv>()?.output.clone(),
        state: Mutex::default(),
    });
    ctx.exec_with_output(command, output.clone()).await?;
    let state = output
        .state
        .lock()
        .map_err(|_| TaskError::operation("Signature result is unavailable"))?;
    Ok(state.1 || state.0 == Verification::MARKER.len())
}

struct Artifact {
    lines: Mutex<ArtifactLines>,
    package: String,
    package_id: Option<String>,
    extensions: &'static [&'static str],
    forward: Arc<dyn TaskOutput>,
    limit: usize,
}

#[derive(Default)]
struct ArtifactLines {
    pending: Vec<u8>,
    found: Vec<std::path::PathBuf>,
}

impl ArtifactLines {
    fn record(&mut self, path: &str) {
        let path = std::path::PathBuf::from(path);
        if !self.found.contains(&path) {
            self.found.push(path);
        }
    }
}

impl Artifact {
    fn parse(&self, lines: &mut ArtifactLines) -> io::Result<Option<String>> {
        let event: serde_json::Value = serde_json::from_slice(&lines.pending)?;
        let reason = event.get("reason").and_then(serde_json::Value::as_str);
        let name = event
            .pointer("/target/name")
            .and_then(serde_json::Value::as_str);
        let matched_package = self.package_id.as_ref().is_none_or(|id| {
            event.get("package_id").and_then(serde_json::Value::as_str) == Some(id.as_str())
        });
        if reason == Some("compiler-artifact")
            && name == Some(self.package.as_str())
            && matched_package
        {
            if self.extensions.is_empty() {
                if let Some(path) = event.get("executable").and_then(serde_json::Value::as_str) {
                    lines.record(path);
                }
            } else if let Some(files) = event.get("filenames").and_then(serde_json::Value::as_array)
            {
                for path in files.iter().filter_map(serde_json::Value::as_str) {
                    if self.extensions.iter().any(|ext| path.ends_with(ext)) {
                        lines.record(path);
                    }
                }
            }
        }
        Ok(if reason == Some("compiler-message") {
            event
                .pointer("/message/rendered")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        } else {
            None
        })
    }
}

impl TaskOutput for Artifact {
    fn write<'a>(&'a self, stream: OutputStream, bytes: &'a [u8]) -> BoxFuture<'a, io::Result<()>> {
        Box::pin(async move {
            if stream == OutputStream::Stderr {
                return self.forward.write(stream, bytes).await;
            }
            let diagnostics = {
                let mut lines = self
                    .lines
                    .lock()
                    .map_err(|_| io::Error::other("Artifact parser is unavailable"))?;
                let mut diagnostics = Vec::new();
                for part in bytes.split_inclusive(|byte| *byte == b'\n') {
                    if part.len() > self.limit.saturating_sub(lines.pending.len()) {
                        return Err(io::Error::other(
                            "A Cargo message exceeds the configured limit",
                        ));
                    }
                    lines.pending.extend_from_slice(part);
                    if part.ends_with(b"\n") {
                        diagnostics.extend(self.parse(&mut lines)?);
                        lines.pending.clear();
                    }
                }
                diagnostics
            };
            for diagnostic in diagnostics {
                self.forward
                    .write(OutputStream::Stderr, diagnostic.as_bytes())
                    .await?;
            }
            Ok(())
        })
    }

    fn flush(&self) -> BoxFuture<'_, io::Result<()>> {
        self.forward.flush()
    }
}

/// Find a package artifact in Cargo build messages.
///
/// # Errors
/// Returns process failures, invalid messages, or a missing artifact error.
pub async fn artifact(
    ctx: &TaskContext,
    command: ProcessCommand,
    package: &str,
    extensions: &'static [&'static str],
) -> Result<std::path::PathBuf, TaskError> {
    let mut found = artifacts(ctx, command, package, extensions).await?;
    found
        .pop()
        .ok_or_else(|| TaskError::operation(format!("Cargo did not produce {package}")))
}

/// Find every package artifact in Cargo build messages.
///
/// One build command that compiles the package for several target triples
/// reports one artifact for each triple. The paths are absolute, so they name
/// the configured Cargo output directory without a guess.
///
/// # Errors
/// Returns process failures, invalid messages, or a missing artifact error.
pub async fn artifacts(
    ctx: &TaskContext,
    command: ProcessCommand,
    package: &str,
    extensions: &'static [&'static str],
) -> Result<Vec<std::path::PathBuf>, TaskError> {
    package_artifacts(ctx, command, None, package, extensions).await
}

pub(super) async fn package_artifacts(
    ctx: &TaskContext,
    command: ProcessCommand,
    package_id: Option<&str>,
    package: &str,
    extensions: &'static [&'static str],
) -> Result<Vec<std::path::PathBuf>, TaskError> {
    let env = ctx.require::<super::NativeBuildEnv>()?;
    let output = Arc::new(Artifact {
        lines: Mutex::default(),
        package: package.to_owned(),
        package_id: package_id.map(str::to_owned),
        extensions,
        forward: ctx.require::<TaskEnv>()?.output.clone(),
        limit: env.cargo_message_bytes,
    });
    ctx.exec_with_output(command, output.clone()).await?;
    let mut state = output
        .lines
        .lock()
        .map_err(|_| TaskError::operation("Artifact parser is unavailable"))?;
    let found = std::mem::take(&mut state.found);
    if found.is_empty() {
        return Err(TaskError::operation(format!(
            "Cargo did not produce {package}"
        )));
    }
    Ok(found)
}
