//! Standard file tools — `read`, `write`, `edit` — over the VFS (spec-60 F05–F07).
//!
//! WHY: the `ToolDeclarations` declares `read`/`edit`/`write` slots but shipped no
//! implementations, so the agent could not touch the filesystem. These are the
//! implementations.
//!
//! WHAT: three `ToolImpl`s, each generic over `F: AsyncVfsFileSystem` and holding
//! an `Arc<F>`. Going through the VFS (rather than `std::fs`) makes the FS base
//! swappable — a real FS, an in-memory `MemoryFs` (tests), an overlay, or a
//! remote FS — and keeps the tools usable on wasm.
//!
//! HOW: the tool is generic; registration monomorphizes it before boxing into
//! `Arc<dyn ToolImpl>`. Args are read from the JSON arguments with `ToolArgs`;
//! results are text.

use foundation_context::Ctx;
use std::sync::Arc;

use async_trait::async_trait;
use foundation_nativeapis::shared::vfs::AsyncVfsFileSystem;

use crate::agentic::tool_impl::{ToolArgs, ToolCallResult, ToolError, ToolImpl};
use crate::types::base_types::Args;
use crate::types::{Tool, ToolArguments, ToolDefinition};

fn exec_err(tool: &str, reason: impl Into<String>) -> ToolError {
    ToolError::Execution {
        tool: tool.into(),
        reason: reason.into(),
    }
}

// ---------------------------------------------------------------------------
// ReadTool (F05)
// ---------------------------------------------------------------------------

/// Read a file's contents via the VFS. Optional `offset`/`limit` select a line
/// range (1-indexed `offset`), else the whole file.
pub struct ReadTool<F> {
    fs: Arc<F>,
}

impl<F: AsyncVfsFileSystem + 'static> ReadTool<F> {
    #[must_use]
    pub fn new(fs: Arc<F>) -> Self {
        Self { fs }
    }
}

#[async_trait]
impl<F: AsyncVfsFileSystem + 'static> ToolImpl for ReadTool<F> {
    fn definition(&self) -> Tool {
        Tool::SingleCommand(Box::new(ToolDefinition {
            name: "read".into(),
            description: "Read a text file. Args: path (required), optional offset (1-indexed \
                          start line) and limit (max lines)."
                .into(),
            arguments: Args::new(
                foundation_jsonschema::scheme::object()
                    .required("path", foundation_jsonschema::scheme::string().min_len(1))
                    .optional("offset", foundation_jsonschema::scheme::integer())
                    .optional("limit", foundation_jsonschema::scheme::integer())
                    .build(),
            ),
            category: "read".into(),
            returns: None,
        }))
    }

    async fn execute(
        &self,
        _ctx: Ctx,
        arguments: ToolArguments,
    ) -> Result<ToolCallResult, ToolError> {
        let args = ToolArgs::new("read", &arguments);
        let path = args.str("path")?.to_string();
        let offset = args.opt_usize("offset")?;
        let limit = args.opt_usize("limit")?;
        let bytes = self
            .fs
            .read_file_async(path.clone())
            .await
            .map_err(|e| exec_err("read", format!("cannot read '{path}': {e}")))?;
        let text = String::from_utf8(bytes)
            .map_err(|_| exec_err("read", format!("'{path}' is not valid UTF-8 text")))?;

        if offset.is_none() && limit.is_none() {
            return Ok(ToolCallResult::text(text));
        }

        // 1-indexed offset; default whole file from the start.
        let start = offset.unwrap_or(1).saturating_sub(1);
        let selected: String = text
            .lines()
            .skip(start)
            .take(limit.unwrap_or(usize::MAX))
            .collect::<Vec<_>>()
            .join("\n");
        Ok(ToolCallResult::text(selected))
    }
}

// ---------------------------------------------------------------------------
// WriteTool (F06)
// ---------------------------------------------------------------------------

/// Create or overwrite a file via the VFS.
pub struct WriteTool<F> {
    fs: Arc<F>,
}

impl<F: AsyncVfsFileSystem + 'static> WriteTool<F> {
    #[must_use]
    pub fn new(fs: Arc<F>) -> Self {
        Self { fs }
    }
}

#[async_trait]
impl<F: AsyncVfsFileSystem + 'static> ToolImpl for WriteTool<F> {
    fn definition(&self) -> Tool {
        Tool::SingleCommand(Box::new(ToolDefinition {
            name: "write".into(),
            description: "Create or overwrite a text file. Args: path (required), content \
                          (required). Returns the number of bytes written."
                .into(),
            arguments: Args::new(
                foundation_jsonschema::scheme::object()
                    .required("path", foundation_jsonschema::scheme::string().min_len(1))
                    .required("content", foundation_jsonschema::scheme::string())
                    .build(),
            ),
            category: "write".into(),
            returns: None,
        }))
    }

    async fn execute(
        &self,
        _ctx: Ctx,
        arguments: ToolArguments,
    ) -> Result<ToolCallResult, ToolError> {
        let args = ToolArgs::new("write", &arguments);
        let path = args.str("path")?.to_string();
        let content = args.str("content")?.to_string();
        let n = content.len();
        self.fs
            .write_file_async(path.clone(), content.into_bytes())
            .await
            .map_err(|e| exec_err("write", format!("cannot write '{path}': {e}")))?;
        Ok(ToolCallResult::text(format!("wrote {n} bytes to {path}")))
    }
}

// ---------------------------------------------------------------------------
// EditTool (F07)

/// `edit`'s arguments. `replace_all` accepts a JSON boolean or `"true"`.
#[derive(serde::Deserialize)]
struct EditArgs {
    path: String,
    old_string: String,
    new_string: String,
    #[serde(default, deserialize_with = "bool_or_text")]
    replace_all: bool,
}

/// A boolean that some models send as the text `"true"` / `"false"`.
fn bool_or_text<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    use serde::de::{Deserialize, Error};
    match serde_json::Value::deserialize(deserializer)? {
        serde_json::Value::Bool(b) => Ok(b),
        serde_json::Value::String(s) if s == "true" => Ok(true),
        serde_json::Value::String(s) if s == "false" => Ok(false),
        other => Err(D::Error::custom(format!("expected a boolean, got {other}"))),
    }
}
// ---------------------------------------------------------------------------

/// Replace an exact string in a file via the VFS. `old_string` must be unique
/// unless `replace_all` is set — mirrors the editor contract.
pub struct EditTool<F> {
    fs: Arc<F>,
}

impl<F: AsyncVfsFileSystem + 'static> EditTool<F> {
    #[must_use]
    pub fn new(fs: Arc<F>) -> Self {
        Self { fs }
    }
}

#[async_trait]
impl<F: AsyncVfsFileSystem + 'static> ToolImpl for EditTool<F> {
    fn definition(&self) -> Tool {
        Tool::SingleCommand(Box::new(ToolDefinition {
            name: "edit".into(),
            description: "Replace an exact string in a file. Args: path, old_string, new_string, \
                          optional replace_all (default false). old_string must be unique unless \
                          replace_all is set."
                .into(),
            arguments: Args::new(
                foundation_jsonschema::scheme::object()
                    .required("path", foundation_jsonschema::scheme::string().min_len(1))
                    .required("old_string", foundation_jsonschema::scheme::string())
                    .required("new_string", foundation_jsonschema::scheme::string())
                    .optional("replace_all", foundation_jsonschema::scheme::boolean())
                    .build(),
            ),
            category: "edit".into(),
            returns: None,
        }))
    }

    async fn execute(
        &self,
        _ctx: Ctx,
        arguments: ToolArguments,
    ) -> Result<ToolCallResult, ToolError> {
        let EditArgs {
            path,
            old_string: old,
            new_string: new,
            replace_all,
        } = ToolArgs::new("edit", &arguments).parse()?;

        let bytes = self
            .fs
            .read_file_async(path.clone())
            .await
            .map_err(|e| exec_err("edit", format!("cannot read '{path}': {e}")))?;
        let text = String::from_utf8(bytes)
            .map_err(|_| exec_err("edit", format!("'{path}' is not valid UTF-8 text")))?;

        let count = text.matches(&old).count();
        if count == 0 {
            return Err(exec_err(
                "edit",
                format!("old_string not found in '{path}'"),
            ));
        }
        if count > 1 && !replace_all {
            return Err(exec_err(
                "edit",
                format!("old_string is not unique in '{path}' ({count} matches); set replace_all"),
            ));
        }

        let updated = if replace_all {
            text.replace(&old, &new)
        } else {
            text.replacen(&old, &new, 1)
        };
        let replaced = if replace_all { count } else { 1 };

        self.fs
            .write_file_async(path.clone(), updated.into_bytes())
            .await
            .map_err(|e| exec_err("edit", format!("cannot write '{path}': {e}")))?;
        Ok(ToolCallResult::text(format!(
            "replaced {replaced} occurrence(s) in {path}"
        )))
    }
}

// ---------------------------------------------------------------------------
// BashTool (F08) — native only
// ---------------------------------------------------------------------------

/// Run a shell command and capture stdout/stderr/exit. Native only; on wasm the
/// tool returns a clear "unsupported on this target" error.
///
/// WHY exec is separate from the VFS: file tools swap the FS base; command
/// execution is a distinct capability that only makes sense on a native host.
pub struct BashTool {
    /// Maximum time before the runner stops the command tree.
    #[cfg(not(target_family = "wasm"))]
    timeout: std::time::Duration,
    /// Maximum number of bytes retained across both output streams.
    #[cfg(not(target_family = "wasm"))]
    output_bytes: usize,
}

impl Default for BashTool {
    fn default() -> Self {
        Self {
            #[cfg(not(target_family = "wasm"))]
            timeout: std::time::Duration::from_secs(120),
            #[cfg(not(target_family = "wasm"))]
            output_bytes: 4 * 1024 * 1024,
        }
    }
}

impl BashTool {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_timeout(timeout: std::time::Duration) -> Self {
        #[cfg(not(target_family = "wasm"))]
        {
            Self {
                timeout,
                ..Self::default()
            }
        }
        #[cfg(target_family = "wasm")]
        {
            let _ = timeout;
            Self::default()
        }
    }

    /// Set the maximum retained output. The default is four mebibytes, the
    /// normal gRPC message limit.
    #[must_use]
    #[cfg(not(target_family = "wasm"))]
    pub fn with_output_bytes(mut self, limit: usize) -> Self {
        self.output_bytes = limit;
        self
    }
}

#[async_trait]
impl ToolImpl for BashTool {
    fn definition(&self) -> Tool {
        Tool::SingleCommand(Box::new(ToolDefinition {
            name: "bash".into(),
            description: "Run a shell command. Args: command (required), optional cwd. Returns \
                          stdout, stderr and the exit code."
                .into(),
            arguments: Args::new(
                foundation_jsonschema::scheme::object()
                    .required(
                        "command",
                        foundation_jsonschema::scheme::string().min_len(1),
                    )
                    .optional("cwd", foundation_jsonschema::scheme::string())
                    .build(),
            ),
            category: "shell".into(),
            returns: None,
        }))
    }

    #[cfg(not(target_family = "wasm"))]
    async fn execute(
        &self,
        ctx: Ctx,
        arguments: ToolArguments,
    ) -> Result<ToolCallResult, ToolError> {
        use foundation_tasks::{Cancellation, ProcessCommand, TaskEnv, TaskError};
        use futures_lite::future::or;

        let args = ToolArgs::new("bash", &arguments);
        let command = args.str("command")?;
        let cwd = args.opt_str("cwd")?;
        let missing = |service: &str| ToolError::MissingEnvironment {
            tool: "bash".into(),
            service: service.into(),
        };
        let tasks = ctx
            .get::<TaskEnv>()
            .ok_or_else(|| missing("process runner"))?;
        let timer = ctx
            .env()
            .and_then(|env| env.timer())
            .ok_or_else(|| missing("timer"))?;
        let deadline = ctx
            .clock()
            .now()
            .checked_add(self.timeout)
            .ok_or_else(|| exec_err("bash", "the deadline exceeds the clock range"))?;
        if tasks.cancellation.is_cancelled() {
            return Err(ToolError::Cancelled("bash".into()));
        }
        if self.timeout.is_zero() {
            return Err(ToolError::ExecutionDeadline {
                tool: "bash".into(),
                cleanup_error: None,
            });
        }

        #[cfg(windows)]
        let mut process = ProcessCommand::new("cmd.exe").args(["/D", "/S", "/C", command]);
        #[cfg(not(windows))]
        let mut process = ProcessCommand::new("sh").args(["-c", command]);
        if let Some(cwd) = cwd {
            process = process.current_dir(cwd);
        }

        let capture = Arc::new(ShellOutput::new(self.output_bytes));
        let cancel = Cancellation::new();
        let mut running = tasks.process.run(process, capture.clone(), cancel.clone());
        let mut cancel_on_drop = CancelShellOnDrop(Some(cancel.clone()));
        let ended = or(
            async { ShellEnd::Exit(running.as_mut().await) },
            or(
                async {
                    timer.sleep_until(ctx.clone(), deadline).await;
                    ShellEnd::Deadline
                },
                async {
                    tasks.cancellation.cancelled().await;
                    ShellEnd::Cancelled
                },
            ),
        )
        .await;
        if matches!(&ended, ShellEnd::Exit(_)) {
            cancel_on_drop.0 = None;
        }
        let code = match ended {
            ShellEnd::Exit(Ok(())) => 0,
            ShellEnd::Exit(Err(TaskError::Exit { code, .. })) => code,
            ShellEnd::Exit(Err(TaskError::Signal { .. })) => -1,
            ShellEnd::Exit(Err(TaskError::Cancelled)) => {
                return Err(ToolError::Cancelled("bash".into()))
            }
            ShellEnd::Exit(Err(error)) => return Err(exec_err("bash", error.to_string())),
            ShellEnd::Deadline | ShellEnd::Cancelled => {
                cancel.cancel();
                let cleanup_error = match running.await {
                    Ok(()) | Err(TaskError::Cancelled) => None,
                    Err(error) => Some(error.to_string()),
                };
                if matches!(ended, ShellEnd::Deadline) {
                    return Err(ToolError::ExecutionDeadline {
                        tool: "bash".into(),
                        cleanup_error,
                    });
                }
                if let Some(error) = cleanup_error {
                    return Err(exec_err(
                        "bash",
                        format!("cancelled command cleanup: {error}"),
                    ));
                }
                return Err(ToolError::Cancelled("bash".into()));
            }
        };
        capture.result(code)
    }

    #[cfg(target_family = "wasm")]
    async fn execute(
        &self,
        _ctx: Ctx,
        _arguments: ToolArguments,
    ) -> Result<ToolCallResult, ToolError> {
        Err(exec_err(
            "bash",
            "shell execution is not supported on this target",
        ))
    }
}

#[cfg(not(target_family = "wasm"))]
struct CancelShellOnDrop(Option<foundation_tasks::Cancellation>);

#[cfg(not(target_family = "wasm"))]
impl Drop for CancelShellOnDrop {
    fn drop(&mut self) {
        if let Some(cancel) = self.0.take() {
            cancel.cancel();
        }
    }
}

#[cfg(not(target_family = "wasm"))]
enum ShellEnd {
    Exit(foundation_tasks::TaskResult),
    Deadline,
    Cancelled,
}

#[cfg(not(target_family = "wasm"))]
struct ShellOutput {
    limit: usize,
    state: std::sync::Mutex<ShellCapture>,
}

#[cfg(not(target_family = "wasm"))]
#[derive(Default)]
struct ShellCapture {
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    truncated: bool,
}

#[cfg(not(target_family = "wasm"))]
impl ShellOutput {
    fn new(limit: usize) -> Self {
        Self {
            limit,
            state: std::sync::Mutex::new(ShellCapture::default()),
        }
    }

    fn result(&self, code: i32) -> Result<ToolCallResult, ToolError> {
        let capture = self
            .state
            .lock()
            .map_err(|error| exec_err("bash", error.to_string()))?;
        let stdout = String::from_utf8_lossy(&capture.stdout);
        let stderr = String::from_utf8_lossy(&capture.stderr);
        let suffix = if capture.truncated {
            "\n[output truncated]"
        } else {
            ""
        };
        Ok(ToolCallResult::text(format!(
            "exit_code: {code}\nstdout:\n{stdout}\nstderr:\n{stderr}{suffix}"
        )))
    }
}

#[cfg(not(target_family = "wasm"))]
impl foundation_tasks::TaskOutput for ShellOutput {
    fn write<'a>(
        &'a self,
        stream: foundation_tasks::OutputStream,
        bytes: &'a [u8],
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = std::io::Result<()>> + Send + 'a>> {
        use foundation_tasks::OutputStream;
        Box::pin(async move {
            let mut capture = self
                .state
                .lock()
                .map_err(|error| std::io::Error::other(error.to_string()))?;
            let remaining = self
                .limit
                .saturating_sub(capture.stdout.len() + capture.stderr.len());
            let take = remaining.min(bytes.len());
            capture.truncated |= take < bytes.len();
            match stream {
                OutputStream::Stdout => capture.stdout.extend_from_slice(&bytes[..take]),
                OutputStream::Stderr => capture.stderr.extend_from_slice(&bytes[..take]),
            }
            Ok(())
        })
    }

    fn flush(
        &self,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = std::io::Result<()>> + Send + '_>> {
        Box::pin(std::future::ready(Ok(())))
    }
}

// ---------------------------------------------------------------------------
// Registration helper (F09) — fill the ToolDeclarations slots from a VFS
// ---------------------------------------------------------------------------

/// Register the standard filesystem tools (`read`/`write`/`edit`) — all backed
/// by the supplied VFS — onto a [`ToolCallManager`]. The manager's
/// [`ToolCallManager::build_toolshed`] then populates the matching `ToolDeclarations`
/// slots automatically (the tools carry `read`/`write`/`edit` categories).
///
/// WHY a VFS parameter: the FS base is swappable — pass a real FS in production,
/// a `MemoryFs` in tests, or an overlay/remote FS — without touching the tools.
pub fn register_file_tools<F: AsyncVfsFileSystem + 'static>(
    manager: &crate::agentic::tool_impl::ToolCallManager,
    fs: Arc<F>,
) {
    manager.register(Arc::new(ReadTool::new(fs.clone())));
    manager.register(Arc::new(WriteTool::new(fs.clone())));
    manager.register(Arc::new(EditTool::new(fs)));
}

/// Register the native shell tool (`bash`). Fills the `shell` `ToolDeclarations` slot.
/// Native only — on wasm the tool exists but returns an "unsupported" error.
pub fn register_shell_tool(manager: &crate::agentic::tool_impl::ToolCallManager) {
    manager.register(Arc::new(BashTool::new()));
}
