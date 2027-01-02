//! Pure-Rust, sans-Input/Output (sans-I/O) Secure Shell (SSH) 2.0 backend powered by `sunset`.
//!
//! This module drives the `sunset` SSH 2.0 client state machine over a standard
//! Transmission Control Protocol (TCP) stream. It does not depend on `tokio`,
//! `libssh2`, or OpenSSL.

use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use base64::Engine as _;
use foundation_context::{Clock, Ctx};
use sunset::{ChanData, ChanHandle, CliEvent, CliSessionExit, Event, PubKey, Runner, SignKey};

use crate::backends::{Backend, HostKeyChecking};
use crate::command::{Command, CommandResult};
use crate::error::{SshKitError, SshKitResult};
use crate::host::Host;

/// Configuration for [`SunsetBackend`].
///
/// Defaults match standard OpenSSH, nginx, and SSH protocol recommendations:
/// - `connect_timeout`: 30 seconds (matches common OpenSSH `ConnectTimeout` defaults).
/// - `io_timeout`: 60 seconds (matches nginx `proxy_read_timeout` default).
/// - `chunk_size`: 32,768 bytes (matches RFC 4254 standard SSH channel packet size).
/// - `max_output_bytes`: 16,777,216 bytes (16 MiB cap for captured command output).
/// - `host_key_checking`: [`HostKeyChecking::AcceptNew`].
/// - `known_hosts_file`: `None` (uses `~/.ssh/known_hosts`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SunsetBackendConfig {
    /// Maximum time to wait for a TCP connection.
    pub connect_timeout: Duration,
    /// Maximum time to wait for each TCP read or write operation.
    pub io_timeout: Duration,
    /// Buffer size in bytes for streaming channel reads and file transfers.
    pub chunk_size: usize,
    /// Maximum bytes captured for standard output or standard error in `execute`.
    pub max_output_bytes: usize,
    /// Policy for SSH host key verification.
    pub host_key_checking: HostKeyChecking,
    /// Optional path to a custom `known_hosts` file.
    pub known_hosts_file: Option<PathBuf>,
}

impl Default for SunsetBackendConfig {
    fn default() -> Self {
        Self {
            connect_timeout: Duration::from_secs(30),
            io_timeout: Duration::from_secs(60),
            chunk_size: 32 * 1024,
            max_output_bytes: 16 * 1024 * 1024,
            host_key_checking: HostKeyChecking::AcceptNew,
            known_hosts_file: None,
        }
    }
}

impl SunsetBackendConfig {
    /// Create a configuration with default settings.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the TCP connection timeout.
    #[must_use]
    pub fn with_connect_timeout(mut self, timeout: Duration) -> Self {
        self.connect_timeout = timeout;
        self
    }

    /// Set the TCP read and write timeout.
    #[must_use]
    pub fn with_io_timeout(mut self, timeout: Duration) -> Self {
        self.io_timeout = timeout;
        self
    }

    /// Set the streaming chunk size in bytes.
    #[must_use]
    pub fn with_chunk_size(mut self, size: usize) -> Self {
        self.chunk_size = size.max(1);
        self
    }

    /// Set the maximum captured bytes for command output streams.
    #[must_use]
    pub fn with_max_output_bytes(mut self, bytes: usize) -> Self {
        self.max_output_bytes = bytes;
        self
    }

    /// Set the SSH host key verification policy.
    #[must_use]
    pub fn with_host_key_checking(mut self, policy: HostKeyChecking) -> Self {
        self.host_key_checking = policy;
        self
    }

    /// Set a custom `known_hosts` file path.
    #[must_use]
    pub fn with_known_hosts_file(mut self, path: impl Into<PathBuf>) -> Self {
        self.known_hosts_file = Some(path.into());
        self
    }
}

/// Pure-Rust SSH 2.0 backend using the sans-I/O `sunset` crate.
///
/// This backend supports Ed25519 and ECDSA P-256 OpenSSH private keys and
/// password authentication.
pub struct SunsetBackend {
    config: SunsetBackendConfig,
    clock: Arc<dyn Clock>,
}

impl SunsetBackend {
    /// Create a backend with an explicit configuration and clock.
    #[must_use]
    pub fn new(config: SunsetBackendConfig, clock: Arc<dyn Clock>) -> Self {
        Self { config, clock }
    }

    /// Create a backend from a context using default configuration.
    ///
    /// # Errors
    ///
    /// Returns [`SshKitError::MissingClock`] when the context has no clock.
    pub fn from_ctx(ctx: &Ctx) -> SshKitResult<Self> {
        Self::from_ctx_with_config(ctx, SunsetBackendConfig::default())
    }

    /// Create a backend from a context with custom configuration.
    ///
    /// # Errors
    ///
    /// Returns [`SshKitError::MissingClock`] when the context has no clock.
    pub fn from_ctx_with_config(ctx: &Ctx, config: SunsetBackendConfig) -> SshKitResult<Self> {
        let clock = ctx.try_clock().ok_or(SshKitError::MissingClock)?;
        Ok(Self::new(config, clock))
    }

    /// Return the active backend configuration.
    #[must_use]
    pub fn config(&self) -> &SunsetBackendConfig {
        &self.config
    }

    /// Load an OpenSSH private key file into a `sunset` signing key.
    ///
    /// # Errors
    ///
    /// Returns [`SshKitError::Operation`] when the file cannot be read or parsed.
    pub fn load_key_file(path: &Path) -> SshKitResult<SignKey> {
        let bytes = std::fs::read(path).map_err(|err| {
            SshKitError::Operation(format!("failed to read SSH key {}: {err}", path.display()))
        })?;
        SignKey::from_openssh(&bytes).map_err(|err| {
            SshKitError::Operation(format!("failed to parse SSH key {}: {err}", path.display()))
                .into()
        })
    }

    /// Verify a presented server host key against the configured policy and `known_hosts` file.
    ///
    /// # Errors
    ///
    /// Returns [`SshKitError::HostKey`] when verification fails or the key does not match.
    pub fn verify_host_key(&self, host: &Host, pubkey: &PubKey<'_>) -> SshKitResult<()> {
        verify_host_key(&self.config, host, pubkey)
    }

    /// Load all candidate signing keys for `host`.
    fn load_host_keys(host: &Host) -> SshKitResult<VecDeque<SignKey>> {
        if !host.key_paths.is_empty() {
            let mut keys = VecDeque::with_capacity(host.key_paths.len());
            for path in &host.key_paths {
                keys.push_back(Self::load_key_file(path)?);
            }
            return Ok(keys);
        }

        if host.password.is_some() {
            return Ok(VecDeque::new());
        }

        let mut keys = VecDeque::new();
        for path in default_identity_files() {
            if let Ok(key) = Self::load_key_file(&path) {
                keys.push_back(key);
            }
        }
        Ok(keys)
    }

    /// Connect to `host` over TCP using the configured connect and I/O timeouts.
    fn connect_tcp(&self, host: &Host) -> SshKitResult<TcpStream> {
        let target = format!("{}:{}", host.hostname, host.port);
        let mut addrs = target.to_socket_addrs().map_err(|err| {
            SshKitError::Operation(format!("failed to resolve {target}: {err}"))
        })?;

        let mut last_err = None;
        for addr in &mut addrs {
            match TcpStream::connect_timeout(&addr, self.config.connect_timeout) {
                Ok(stream) => {
                    stream
                        .set_read_timeout(Some(self.config.io_timeout))
                        .map_err(|err| {
                            SshKitError::Operation(format!("failed to set read timeout: {err}"))
                        })?;
                    stream
                        .set_write_timeout(Some(self.config.io_timeout))
                        .map_err(|err| {
                            SshKitError::Operation(format!("failed to set write timeout: {err}"))
                        })?;
                    let _ = stream.set_nodelay(true);
                    return Ok(stream);
                }
                Err(err) => last_err = Some(err),
            }
        }

        let detail = last_err.map_or_else(
            || "no socket addresses returned".to_string(),
            |err| err.to_string(),
        );
        Err(SshKitError::Operation(format!("failed to connect to {target}: {detail}")).into())
    }

    /// Drive one SSH `exec` channel over TCP until the channel closes or the peer disconnects.
    fn run_exec_session(
        &self,
        host: &Host,
        remote_command: &str,
        mut upload_source: Option<&mut File>,
        mut on_data: impl FnMut(ChanData, &[u8]) -> SshKitResult<()>,
    ) -> SshKitResult<i32> {
        let mut state = ClientSessionState {
            remaining_keys: Self::load_host_keys(host)?,
            password_tried: false,
            phase: SessionPhase::Authenticating,
            chan: None,
            exit_code: None,
        };
        let mut stream = self.connect_tcp(host)?;
        let mut runner = Runner::new_client_owned();

        let chunk_size = self.config.chunk_size.max(1);
        let mut net_buf = vec![0u8; chunk_size];
        let mut net_pos = 0usize;
        let mut net_len = 0usize;
        let mut chan_buf = vec![0u8; chunk_size];
        let mut upload_buf = vec![0u8; chunk_size];
        let mut upload_pos = 0usize;
        let mut upload_len = 0usize;
        let mut upload_eof = upload_source.is_none();

        loop {
            flush_runner_output(&mut runner, &mut stream, state.exec_sent() && upload_eof)?;

            if net_pos < net_len && runner.is_input_ready() {
                let consumed = runner.input(&net_buf[net_pos..net_len]).map_err(|err| {
                    SshKitError::Operation(format!("ssh protocol input error: {err}"))
                })?;
                net_pos += consumed;
            }

            self.step_client_events(&mut runner, host, remote_command, &mut state)?;

            if let Some(ref handle) = state.chan {
                drain_channel_data(&mut runner, handle, &mut chan_buf, &mut on_data)?;
            }

            if state.exec_sent() && !upload_eof {
                if let Some(ref handle) = state.chan {
                    let wrote_any = pump_upload_chunk(
                        &mut runner,
                        handle,
                        &mut upload_source,
                        &mut upload_buf,
                        &mut upload_pos,
                        &mut upload_len,
                        &mut upload_eof,
                    )?;
                    if wrote_any {
                        flush_runner_output(&mut runner, &mut stream, false)?;
                        continue;
                    }
                }
            }

            flush_runner_output(&mut runner, &mut stream, state.exec_sent() && upload_eof)?;

            let channel_done = state.chan.as_ref().is_some_and(|handle| {
                runner.is_channel_closed(handle)
                    || (runner.is_channel_eof(handle) && state.exit_code.is_some())
            });
            if channel_done {
                if let Some(handle) = state.chan.take() {
                    let _ = drain_channel_data(&mut runner, &handle, &mut chan_buf, &mut on_data);
                    let _ = runner.channel_done(handle);
                }
                flush_runner_output(&mut runner, &mut stream, true)?;
                break;
            }

            if state.is_defunct() {
                break;
            }

            if net_pos < net_len && runner.is_input_ready() {
                continue;
            }

            if runner.is_input_ready() {
                match stream.read(&mut net_buf) {
                    Ok(0) => runner.close_input(),
                    Ok(n) => {
                        net_pos = 0;
                        net_len = n;
                    }
                    Err(err) => {
                        return Err(
                            SshKitError::Operation(format!("ssh tcp read failed: {err}")).into(),
                        );
                    }
                }
            } else if !runner.is_output_pending() {
                return Err(SshKitError::Operation(
                    "ssh state machine stalled with no pending I/O".to_string(),
                )
                .into());
            }
        }

        if !state.is_authenticated() {
            return Err(SshKitError::Operation(format!(
                "ssh authentication failed for {}@{}:{}",
                host.user, host.hostname, host.port
            ))
            .into());
        }

        Ok(state.exit_code.unwrap_or(0))
    }

    /// Advance the `sunset` client runner until it yields `Event::None` or `CliEvent::Defunct`.
    fn step_client_events(
        &self,
        runner: &mut Runner<'static, sunset::Client>,
        host: &Host,
        remote_command: &str,
        state: &mut ClientSessionState,
    ) -> SshKitResult<()> {
        loop {
            let mut open_session = false;
            let mut stop_progress = false;
            match runner.progress() {
                Ok(Event::Cli(CliEvent::Hostkey(check))) => {
                    let pubkey = check.hostkey().map_err(|err| {
                        SshKitError::HostKey(format!("failed to read server host key: {err}"))
                    })?;
                    if let Err(err) = self.verify_host_key(host, &pubkey) {
                        let _ = check.reject();
                        return Err(err);
                    }
                    check.accept().map_err(|err| {
                        SshKitError::Operation(format!("failed to accept host key: {err}"))
                    })?;
                }
                Ok(Event::Cli(CliEvent::Username(req))) => {
                    req.username(&host.user).map_err(|err| {
                        SshKitError::Operation(format!("failed to send username: {err}"))
                    })?;
                }
                Ok(Event::Cli(CliEvent::Pubkey(req))) => {
                    if let Some(key) = state.remaining_keys.pop_front() {
                        req.pubkey(key).map_err(|err| {
                            SshKitError::Operation(format!("failed to offer public key: {err}"))
                        })?;
                    } else {
                        req.skip().map_err(|err| {
                            SshKitError::Operation(format!("failed to skip public key auth: {err}"))
                        })?;
                    }
                }
                Ok(Event::Cli(CliEvent::Password(req))) => {
                    if !state.password_tried {
                        if let Some(ref password) = host.password {
                            state.password_tried = true;
                            req.password(password).map_err(|err| {
                                SshKitError::Operation(format!("failed to send password: {err}"))
                            })?;
                            continue;
                        }
                    }
                    req.skip().map_err(|err| {
                        SshKitError::Operation(format!("failed to skip password auth: {err}"))
                    })?;
                }
                Ok(Event::Cli(CliEvent::AgentSign(req))) => {
                    req.skip().map_err(|err| {
                        SshKitError::Operation(format!("failed to skip agent signing: {err}"))
                    })?;
                }
                Ok(Event::Cli(CliEvent::Authenticated)) => {
                    state.phase = SessionPhase::Authenticated;
                    open_session = true;
                }
                Ok(Event::Cli(CliEvent::SessionOpened(mut opener))) => {
                    opener.exec(remote_command).map_err(|err| {
                        SshKitError::Operation(format!("failed to send exec request: {err}"))
                    })?;
                    state.phase = SessionPhase::ExecRunning;
                }
                Ok(Event::Cli(CliEvent::SessionExit(exit))) => {
                    state.exit_code = Some(match exit {
                        CliSessionExit::Status(code) => i32::try_from(code).unwrap_or(i32::MAX),
                        CliSessionExit::Signal(_) => -1,
                    });
                }
                Ok(Event::Cli(CliEvent::Defunct)) => {
                    state.mark_defunct();
                    stop_progress = true;
                }
                Ok(Event::Cli(CliEvent::Banner(_) | CliEvent::PollAgain) | Event::Progressed) => {}
                Ok(Event::None) => {
                    stop_progress = true;
                }
                Ok(Event::Serv(_)) => {
                    return Err(SshKitError::Operation(
                        "unexpected server event on client runner".to_string(),
                    )
                    .into());
                }
                Err(err) => {
                    return Err(SshKitError::Operation(format!("ssh session error: {err}")).into());
                }
            }

            if open_session {
                let handle = runner.open_client_session().map_err(|err| {
                    SshKitError::Operation(format!("failed to open session channel: {err}"))
                })?;
                state.chan = Some(handle);
            }

            if stop_progress {
                return Ok(());
            }
        }
    }
}

impl Backend for SunsetBackend {
    fn execute(&self, host: &Host, cmd: &Command) -> SshKitResult<CommandResult> {
        let start = self.clock.now();
        let shell_cmd = cmd.to_shell_command();
        let max_bytes = self.config.max_output_bytes;
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();

        let exit_code = self.run_exec_session(host, &shell_cmd, None, |dt, chunk| {
            let target = match dt {
                ChanData::Normal => &mut stdout,
                ChanData::Stderr => &mut stderr,
            };
            append_bounded(target, chunk, max_bytes);
            Ok(())
        })?;

        let runtime = self.clock.now().saturating_duration_since(start);
        Ok(CommandResult {
            exit_code,
            stdout: String::from_utf8_lossy(&stdout).into_owned(),
            stderr: String::from_utf8_lossy(&stderr).into_owned(),
            runtime,
            host: format!("{}@{}", host.user, host.hostname),
        })
    }

    fn upload(&self, host: &Host, local: &Path, remote: &Path) -> SshKitResult<()> {
        let mut local_file = File::open(local).map_err(|err| {
            SshKitError::Operation(format!("failed to open local file {}: {err}", local.display()))
        })?;
        let file_len = local_file
            .metadata()
            .map_err(|err| {
                SshKitError::Operation(format!(
                    "failed to stat local file {}: {err}",
                    local.display()
                ))
            })?
            .len();

        let remote_cmd = format!(
            "head -c {file_len} > {}",
            shell_quote(&remote.to_string_lossy())
        );
        let max_bytes = self.config.max_output_bytes;
        let mut stderr = Vec::new();

        let exit_code =
            self.run_exec_session(host, &remote_cmd, Some(&mut local_file), |dt, chunk| {
                if matches!(dt, ChanData::Stderr) {
                    append_bounded(&mut stderr, chunk, max_bytes);
                }
                Ok(())
            })?;

        if exit_code != 0 {
            let msg = String::from_utf8_lossy(&stderr);
            return Err(SshKitError::Operation(format!(
                "ssh upload failed with exit code {exit_code}: {}",
                msg.trim()
            ))
            .into());
        }
        Ok(())
    }

    fn download(&self, host: &Host, remote: &Path, local: &Path) -> SshKitResult<()> {
        let mut local_file = File::create(local).map_err(|err| {
            SshKitError::Operation(format!(
                "failed to create local file {}: {err}",
                local.display()
            ))
        })?;

        let remote_cmd = format!("cat {}", shell_quote(&remote.to_string_lossy()));
        let max_bytes = self.config.max_output_bytes;
        let mut stderr = Vec::new();

        let exit_code = self.run_exec_session(host, &remote_cmd, None, |dt, chunk| match dt {
            ChanData::Normal => local_file.write_all(chunk).map_err(|err| {
                SshKitError::Operation(format!(
                    "failed to write local file {}: {err}",
                    local.display()
                ))
                .into()
            }),
            ChanData::Stderr => {
                append_bounded(&mut stderr, chunk, max_bytes);
                Ok(())
            }
        })?;

        local_file.flush().map_err(|err| {
            SshKitError::Operation(format!(
                "failed to flush local file {}: {err}",
                local.display()
            ))
        })?;

        if exit_code != 0 {
            let msg = String::from_utf8_lossy(&stderr);
            return Err(SshKitError::Operation(format!(
                "ssh download failed with exit code {exit_code}: {}",
                msg.trim()
            ))
            .into());
        }
        Ok(())
    }
}

/// Flush all queued wire bytes from the `sunset` runner to the TCP stream.
fn flush_runner_output(
    runner: &mut Runner<'static, sunset::Client>,
    stream: &mut TcpStream,
    allow_output_eof: bool,
) -> SshKitResult<()> {
    while runner.is_output_pending() {
        let out = runner.output_buf();
        if out.is_empty() {
            break;
        }
        match stream.write(out) {
            Ok(0) => {
                if allow_output_eof {
                    runner.close_output();
                    return Ok(());
                }
                return Err(SshKitError::Operation("ssh tcp write closed".to_string()).into());
            }
            Ok(written) => {
                runner.consume_output(written);
            }
            Err(err)
                if allow_output_eof
                    && matches!(
                        err.kind(),
                        std::io::ErrorKind::BrokenPipe | std::io::ErrorKind::ConnectionReset
                    ) =>
            {
                runner.close_output();
                return Ok(());
            }
            Err(err) => {
                return Err(
                    SshKitError::Operation(format!("ssh tcp write failed: {err}")).into(),
                );
            }
        }
    }
    Ok(())
}

/// Read all currently buffered channel payloads and pass them to `on_data`.
fn drain_channel_data(
    runner: &mut Runner<'static, sunset::Client>,
    handle: &ChanHandle,
    chan_buf: &mut [u8],
    on_data: &mut impl FnMut(ChanData, &[u8]) -> SshKitResult<()>,
) -> SshKitResult<()> {
    while let Some((chan_num, _dt, _len)) = runner.read_channel_ready() {
        if chan_num != handle.num() {
            break;
        }
        let (read_len, actual_dt) = runner
            .read_channel_either(handle, chan_buf)
            .map_err(|err| SshKitError::Operation(format!("ssh channel read failed: {err}")))?;
        if read_len == 0 {
            break;
        }
        on_data(actual_dt, &chan_buf[..read_len])?;
    }
    Ok(())
}

/// Stream one bounded chunk from `upload_source` into the SSH channel when window space allows.
fn pump_upload_chunk(
    runner: &mut Runner<'static, sunset::Client>,
    handle: &ChanHandle,
    upload_source: &mut Option<&mut File>,
    upload_buf: &mut [u8],
    upload_pos: &mut usize,
    upload_len: &mut usize,
    upload_eof: &mut bool,
) -> SshKitResult<bool> {
    let avail = match runner.write_channel_ready(handle, ChanData::Normal) {
        Ok(Some(0)) => return Ok(false),
        Ok(Some(n)) => n,
        Ok(None) => {
            *upload_eof = true;
            return Ok(false);
        }
        Err(err) => {
            return Err(SshKitError::Operation(format!(
                "ssh channel write check failed: {err}"
            ))
            .into());
        }
    };

    if *upload_pos == *upload_len {
        let Some(file) = upload_source.as_deref_mut() else {
            *upload_eof = true;
            return Ok(false);
        };
        let n = file
            .read(upload_buf)
            .map_err(|err| SshKitError::Operation(format!("failed to read upload file: {err}")))?;
        if n == 0 {
            *upload_eof = true;
            return Ok(false);
        }
        *upload_pos = 0;
        *upload_len = n;
    }

    let remaining = *upload_len - *upload_pos;
    let to_write = remaining.min(avail);
    let written = runner
        .write_channel(
            handle,
            ChanData::Normal,
            &upload_buf[*upload_pos..*upload_pos + to_write],
        )
        .map_err(|err| SshKitError::Operation(format!("ssh channel write failed: {err}")))?;
    *upload_pos += written;
    Ok(written > 0)
}

/// Append `chunk` to `target` without exceeding `max_bytes`.
fn append_bounded(target: &mut Vec<u8>, chunk: &[u8], max_bytes: usize) {
    let remaining = max_bytes.saturating_sub(target.len());
    if remaining == 0 {
        return;
    }
    let take = chunk.len().min(remaining);
    target.extend_from_slice(&chunk[..take]);
}

/// Quote a path safely for POSIX shell execution.
fn shell_quote(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('\'');
    for ch in value.chars() {
        if ch == '\'' {
            out.push_str("'\\''");
        } else {
            out.push(ch);
        }
    }
    out.push('\'');
    out
}

/// Lifecycle phase of one `sunset` client session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SessionPhase {
    Authenticating,
    Authenticated,
    ExecRunning,
    DefunctBeforeAuth,
    DefunctAfterAuth,
}

/// Mutable protocol state for one `sunset` client execution session.
struct ClientSessionState {
    remaining_keys: VecDeque<SignKey>,
    password_tried: bool,
    phase: SessionPhase,
    chan: Option<ChanHandle>,
    exit_code: Option<i32>,
}

impl ClientSessionState {
    fn is_authenticated(&self) -> bool {
        matches!(
            self.phase,
            SessionPhase::Authenticated
                | SessionPhase::ExecRunning
                | SessionPhase::DefunctAfterAuth
        )
    }

    fn exec_sent(&self) -> bool {
        matches!(self.phase, SessionPhase::ExecRunning)
    }

    fn is_defunct(&self) -> bool {
        matches!(
            self.phase,
            SessionPhase::DefunctBeforeAuth | SessionPhase::DefunctAfterAuth
        )
    }

    fn mark_defunct(&mut self) {
        self.phase = if self.is_authenticated() {
            SessionPhase::DefunctAfterAuth
        } else {
            SessionPhase::DefunctBeforeAuth
        };
    }
}

/// Outcome of scanning an OpenSSH `known_hosts` file for a host key.
enum KnownHostsScan {
    Matched,
    Mismatch,
    Revoked,
    NotFound,
}

/// Scan `content` for entries matching `host_entry`, `algo`, and `key_b64`.
fn scan_known_hosts(content: &str, host_entry: &str, algo: &str, key_b64: &str) -> KnownHostsScan {
    let mut matched = false;
    let mut mismatch = false;

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let mut parts = line.split_whitespace();
        let Some(first) = parts.next() else {
            continue;
        };

        let (marker, hosts_field) = if first.starts_with('@') {
            let Some(hosts) = parts.next() else {
                continue;
            };
            (Some(first), hosts)
        } else {
            (None, first)
        };

        if marker == Some("@cert-authority") {
            continue;
        }

        let (Some(entry_algo), Some(entry_b64)) = (parts.next(), parts.next()) else {
            continue;
        };

        if !hosts_field.split(',').any(|pattern| pattern == host_entry) {
            continue;
        }

        if marker == Some("@revoked") {
            if entry_algo == algo && entry_b64 == key_b64 {
                return KnownHostsScan::Revoked;
            }
            continue;
        }

        if entry_algo == algo && entry_b64 == key_b64 {
            matched = true;
        } else {
            mismatch = true;
        }
    }

    if matched {
        KnownHostsScan::Matched
    } else if mismatch {
        KnownHostsScan::Mismatch
    } else {
        KnownHostsScan::NotFound
    }
}

/// Verify a server public key against `known_hosts` using the configured policy.
fn verify_host_key(
    config: &SunsetBackendConfig,
    host: &Host,
    pubkey: &PubKey<'_>,
) -> SshKitResult<()> {
    if config.host_key_checking == HostKeyChecking::No {
        return Ok(());
    }

    let algo = pubkey.algorithm_name().map_err(|_| {
        SshKitError::HostKey(format!(
            "unsupported server host key algorithm for {}:{}",
            host.hostname, host.port
        ))
    })?;

    let mut wire_blob = Vec::new();
    sunset::sshwire::ssh_push_vec(&mut wire_blob, pubkey).map_err(|err| {
        SshKitError::HostKey(format!("failed to encode server host key: {err}"))
    })?;
    let key_b64 = base64::engine::general_purpose::STANDARD.encode(&wire_blob);

    let kh_path = config
        .known_hosts_file
        .clone()
        .or_else(|| dirs::home_dir().map(|h| h.join(".ssh").join("known_hosts")));

    let Some(kh_path) = kh_path else {
        return match config.host_key_checking {
            HostKeyChecking::Yes => Err(SshKitError::HostKey(format!(
                "cannot verify host key for {}:{} without a known_hosts path",
                host.hostname, host.port
            ))
            .into()),
            HostKeyChecking::AcceptNew | HostKeyChecking::No => Ok(()),
        };
    };

    let host_entry = format_known_hosts_host(&host.hostname, host.port);
    let content = std::fs::read_to_string(&kh_path).unwrap_or_default();

    match scan_known_hosts(&content, &host_entry, algo, &key_b64) {
        KnownHostsScan::Matched => Ok(()),
        KnownHostsScan::Revoked => Err(SshKitError::HostKey(format!(
            "host key for {}:{} is revoked in {}",
            host.hostname,
            host.port,
            kh_path.display()
        ))
        .into()),
        KnownHostsScan::Mismatch => {
            tracing::error!(
                host = %host.hostname,
                port = host.port,
                known_hosts = %kh_path.display(),
                "SSH host key mismatch; refusing connection"
            );
            Err(SshKitError::HostKey(format!(
                "host key mismatch for {}:{} in {}",
                host.hostname,
                host.port,
                kh_path.display()
            ))
            .into())
        }
        KnownHostsScan::NotFound => match config.host_key_checking {
            HostKeyChecking::Yes => Err(SshKitError::HostKey(format!(
                "host {}:{} is not present in {}",
                host.hostname,
                host.port,
                kh_path.display()
            ))
            .into()),
            HostKeyChecking::AcceptNew => {
                if let Some(parent) = kh_path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&kh_path) {
                    let _ = writeln!(file, "{host_entry} {algo} {key_b64}");
                }
                tracing::info!(
                    host = %host.hostname,
                    port = host.port,
                    "TOFU: added new host key to known_hosts"
                );
                Ok(())
            }
            HostKeyChecking::No => Ok(()),
        },
    }
}

/// Format a hostname and port in OpenSSH `known_hosts` format.
fn format_known_hosts_host(hostname: &str, port: u16) -> String {
    if port == 22 {
        hostname.to_string()
    } else {
        format!("[{hostname}]:{port}")
    }
}

/// Return existing default OpenSSH identity files supported by `sunset`.
fn default_identity_files() -> Vec<PathBuf> {
    let Some(ssh_dir) = dirs::home_dir().map(|h| h.join(".ssh")) else {
        return Vec::new();
    };
    ["id_ed25519", "id_ecdsa"]
        .iter()
        .map(|name| ssh_dir.join(name))
        .filter(|path| path.exists())
        .collect()
}
