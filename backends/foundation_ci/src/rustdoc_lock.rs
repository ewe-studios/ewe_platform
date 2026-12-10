//! Hold Cargo's per-build-unit locks while a doc-test runs.
//!
//! WHY: Cargo uses fine-grained locking. A build takes a shared lock on every
//! build unit it uses, then releases those locks before the test phase. A
//! doc-test runs `rustdoc --test` in the test phase with no unit lock held.
//! rustdoc reads the `--extern` files from the shared target. A concurrent
//! build in another worktree can replace those files, and rustdoc then answers
//! `error[E0463]: can't find crate` for every replaced dependency.
//!
//! WHAT: The runner sets `RUSTDOC` to this binary. Cargo calls it as rustdoc.
//! For a doc-test, the wrapper takes an exclusive lock on every build unit
//! that the command reads. Cargo takes a shared lock on a unit before it uses
//! it and unlocks it before it rebuilds. A competing build therefore waits
//! until the doc-test finishes. A non-doc rustdoc call runs unchanged.
//!
//! HOW: The unit directories come from the `--extern` paths and the
//! `-L dependency=` search paths. Cargo puts each unit in
//! `<build-dir>/<profile>/build/<package>/<hash>/`, and its lock file is
//! `.lock` in that directory. The wrapper takes an exclusive lock on each unit
//! and a shared lock on `<build-dir>/<profile>/.cargo-build-lock`. A normal
//! build also takes the build-directory lock shared, and `cargo clean` takes
//! it exclusively, so the shared lock keeps a clean from deleting the inputs.
//! The wrapper tries the locks without blocking and retries with a back-off. A
//! non-blocking attempt avoids a deadlock with a Cargo process that holds some
//! of the locks.
//!
//! LIMIT: a doc-test that starts a Cargo build in the same target deadlocks
//! against the wrapper's locks (#1463). The wrapper watches its rustdoc child.
//! When a nested Cargo process appears, it stops the run and answers
//! a typed error at once, before the package timeout. A bare `rustc` child is
//! normal doctest compilation, not a nested build (#1518). Move such coverage to an
//! integration test, which the wrapper does not cover.

#[cfg(unix)]
use std::collections::HashMap;
use std::{
    collections::BTreeSet,
    env,
    ffi::{OsStr, OsString},
    fs::{File, OpenOptions, TryLockError},
    io::Write,
    path::{Path, PathBuf},
    process::{Command, ExitCode, ExitStatus},
    sync::atomic::{AtomicU64, Ordering},
    thread::sleep,
    time::{Duration, Instant},
};

/// The real rustdoc path. The runner sets it, and its presence switches this
/// binary into wrapper mode.
pub const REAL_RUSTDOC: &str = "EWE_RUSTDOC_REAL";
/// The longest wait for the build-unit locks, in seconds.
pub const LOCK_TIMEOUT: &str = "EWE_RUSTDOC_LOCK_TIMEOUT_SECS";
/// How often the wrapper checks its rustdoc child for a nested Cargo process,
/// in milliseconds.
pub const WATCH_POLL: &str = "EWE_RUSTDOC_WATCH_POLL_MS";
/// The default lock wait when the runner does not set the timeout.
pub const DEFAULT_LOCK_TIMEOUT_SECONDS: u64 = 600;
/// The default nested-build poll interval, in milliseconds. Cargo reports a
/// blocked lock within a second; 200 ms catches it well before a job timeout.
pub const DEFAULT_WATCH_POLL_MILLIS: u64 = 200;
/// The exit code when the locks cannot be taken in time.
const LOCK_TIMEOUT_EXIT: u8 = 97;

/// Return true when Cargo starts this binary as the rustdoc wrapper.
///
/// The arguments decide, not the environment: a test child inherits the
/// environment, and a nested `foundation-ci` call must still run its own
/// subcommand. Cargo starts rustdoc with `--crate-name`, `--crate-type` or
/// `--test`, or with `-vV` for its version.
///
/// Cargo may pass the arguments through a response file (`@path`) on Windows.
/// Expand it first, or a lone `@path` token hides the rustdoc arguments.
#[must_use]
pub fn is_wrapper_invocation() -> bool {
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    is_wrapper_args(&args)
}

/// Return true when `args` name a rustdoc call, after response-file expansion.
#[must_use]
pub fn is_wrapper_args(args: &[OsString]) -> bool {
    looks_like_rustdoc(&expand_args(args))
}

/// Expand Cargo's response-file arguments (`@path`) the way rustdoc does.
///
/// Cargo writes one argument per line, terminated by a line feed; a carriage
/// return comes before the line feed on Windows. An empty line is not an
/// argument. A file that cannot be read stays as its raw `@path` token, so
/// rustdoc reports it.
#[must_use]
pub fn expand_args(args: &[OsString]) -> Vec<OsString> {
    let mut expanded = Vec::with_capacity(args.len());
    for arg in args {
        let Some(path) = arg
            .to_str()
            .and_then(|text| text.strip_prefix('@'))
            .filter(|path| !path.is_empty())
        else {
            expanded.push(arg.clone());
            continue;
        };
        match std::fs::read_to_string(path) {
            Ok(contents) => expanded.extend(
                contents
                    .split('\n')
                    .map(|line| line.strip_suffix('\r').unwrap_or(line))
                    .filter(|line| !line.is_empty())
                    .map(OsString::from),
            ),
            Err(_) => expanded.push(arg.clone()),
        }
    }
    expanded
}

/// Return true when the arguments belong to a rustdoc call from Cargo.
#[must_use]
pub fn looks_like_rustdoc(args: &[OsString]) -> bool {
    args.iter()
        .any(|arg| arg == "--crate-name" || arg == "--crate-type" || arg == "--test")
        || (args.len() == 1 && args[0] == "-vV")
}

/// Run as the doctest rustdoc wrapper. Returns the process exit code.
pub fn run_entry() -> ExitCode {
    let real = env::var_os(REAL_RUSTDOC)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(toolchain_rustdoc);
    // Expand any response file before the doc-test checks and the rustdoc
    // call, so rustdoc never receives the raw `@path` token (issue #1505).
    let args = expand_args(&env::args_os().skip(1).collect::<Vec<_>>());
    if !is_doc_test(&args) {
        return run_rustdoc(&real, &args);
    }
    let units = unit_dirs(&args);
    let locks = match lock_inputs(&units, lock_timeout()) {
        Ok(locks) => locks,
        Err(error) => {
            eprintln!("foundation-ci: doc-test lock: {error}");
            return ExitCode::from(LOCK_TIMEOUT_EXIT);
        }
    };
    let code = run_doc_test(&real, &args);
    drop(locks);
    code
}

/// Return true when the rustdoc arguments run a doc-test.
#[must_use]
pub fn is_doc_test(args: &[OsString]) -> bool {
    args.iter().any(|arg| arg == "--test")
}

/// The rustdoc of the selected toolchain. Cargo starts the wrapper with the
/// pinned toolchain, so `rustup which rustdoc` names the same binary. The
/// runner normally passes the path in [`REAL_RUSTDOC`], so this is a fallback.
fn toolchain_rustdoc() -> OsString {
    let output = Command::new("rustup").args(["which", "rustdoc"]).output();
    if let Ok(output) = output {
        if output.status.success() {
            if let Ok(text) = String::from_utf8(output.stdout) {
                let text = text.trim();
                if !text.is_empty() {
                    return text.into();
                }
            }
        }
    }
    OsString::from("rustdoc")
}

/// The sequence for unique response-file names in one process.
static RESPONSE_FILE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// A response file that keeps a rustdoc command line short.
///
/// WHY: an expanded Cargo doctest command line can exceed the Windows command
/// line limit, so rustdoc fails with `os error 206` (issue #1523).
///
/// WHAT: write one argument per line, in the format Cargo uses. rustdoc reads
/// `@path`. The `Drop` removes the file on every path, including a failed
/// spawn.
struct ResponseFile {
    path: PathBuf,
}

impl ResponseFile {
    fn write(args: &[OsString]) -> std::io::Result<Self> {
        let sequence = RESPONSE_FILE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let path = env::temp_dir().join(format!(
            "foundation-ci-rustdoc-{}-{sequence}.argfile",
            std::process::id()
        ));
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        for arg in args {
            file.write_all(arg.as_encoded_bytes())?;
            file.write_all(b"\n")?;
        }
        file.sync_all()?;
        Ok(Self { path })
    }

    /// The `@path` argument for rustdoc.
    fn argument(&self) -> OsString {
        let mut argument = OsString::from("@");
        argument.push(&self.path);
        argument
    }
}

impl Drop for ResponseFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Run the real rustdoc with the expanded arguments in a response file.
///
/// The expanded Cargo doctest command line can exceed the Windows limit. Write
/// the arguments to a file and pass `@path`, then delete the file (#1523).
fn run_rustdoc(real: &OsStr, args: &[OsString]) -> ExitCode {
    let response = match ResponseFile::write(args) {
        Ok(response) => response,
        Err(error) => {
            eprintln!("foundation-ci: cannot write the rustdoc response file: {error}");
            return ExitCode::FAILURE;
        }
    };
    match Command::new(real).arg(response.argument()).status() {
        Ok(status) => exit_code(status),
        Err(error) => {
            eprintln!(
                "foundation-ci: cannot run rustdoc {}: {error}",
                Path::new(real).display()
            );
            ExitCode::FAILURE
        }
    }
}

/// Map a child exit status to this wrapper's exit code.
fn exit_code(status: ExitStatus) -> ExitCode {
    status
        .code()
        .and_then(|code| u8::try_from(code).ok())
        .map_or(ExitCode::FAILURE, ExitCode::from)
}

/// Run a doc-test and watch for a nested Cargo build.
///
/// WHY: a doc-test can start `cargo build` in the target that this wrapper
/// locked. The nested build waits for the lock, the doc-test waits for the
/// build, and the wrapper waits for rustdoc, so the job hangs until its
/// timeout (issue #1463).
///
/// WHAT: the rustdoc child runs normally. When a nested `cargo` process
/// appears under it, the wrapper stops the run and returns the lock error code
/// with a message that names the conflict. A bare `rustc` child comes from
/// rustdoc's doctest compilation and is left alone (issue #1518).
///
/// HOW: a process-table poll. The nested build is a descendant of the rustdoc
/// child, and it stays alive while it waits for the lock, so one poll sees it.
/// The expanded arguments travel in a response file, so the child command line
/// stays short (issue #1523).
#[cfg(unix)]
fn run_doc_test(real: &OsStr, args: &[OsString]) -> ExitCode {
    let response = match ResponseFile::write(args) {
        Ok(response) => response,
        Err(error) => {
            eprintln!("foundation-ci: cannot write the rustdoc response file: {error}");
            return ExitCode::FAILURE;
        }
    };
    let mut child = match Command::new(real).arg(response.argument()).spawn() {
        Ok(child) => child,
        Err(error) => {
            eprintln!(
                "foundation-ci: cannot run rustdoc {}: {error}",
                Path::new(real).display()
            );
            return ExitCode::FAILURE;
        }
    };
    let poll = watch_poll();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return exit_code(status),
            Ok(None) => {}
            Err(error) => {
                eprintln!("foundation-ci: cannot read the rustdoc status: {error}");
                return ExitCode::FAILURE;
            }
        }
        if let Some(table) = ProcessTable::read() {
            if let Some((pid, name)) = table.nested_build(child.id()) {
                let _ = kill_tree(child.id(), &table);
                let _ = child.wait();
                eprintln!(
                    "foundation-ci: doc-test lock: the doc-test started a nested Cargo build \
                     ({name}, pid {pid}) in the same target. It waits on the build inputs this \
                     wrapper holds. Move that coverage to an integration test (issue #1463)."
                );
                return ExitCode::from(LOCK_TIMEOUT_EXIT);
            }
        }
        sleep(poll);
    }
}

/// Non-unix targets have no portable process table; run rustdoc directly.
#[cfg(not(unix))]
fn run_doc_test(real: &OsStr, args: &[OsString]) -> ExitCode {
    run_rustdoc(real, args)
}

/// The nested-build poll interval, in milliseconds.
fn watch_poll() -> Duration {
    env::var(WATCH_POLL)
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|millis| *millis >= 10)
        .map_or(
            Duration::from_millis(DEFAULT_WATCH_POLL_MILLIS),
            Duration::from_millis,
        )
}

/// A snapshot of the process table: each process's parent and command.
#[cfg(unix)]
struct ProcessTable {
    parent: HashMap<u32, u32>,
    command: HashMap<u32, String>,
}

#[cfg(unix)]
impl ProcessTable {
    /// Read the process table from `ps`. Returns `None` when `ps` fails.
    fn read() -> Option<Self> {
        let output = Command::new("ps")
            .args(["-axo", "pid=,ppid=,comm="])
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&output.stdout);
        let mut table = Self {
            parent: HashMap::new(),
            command: HashMap::new(),
        };
        for line in text.lines() {
            let Some((pid, rest)) = line.trim_start().split_once(char::is_whitespace) else {
                continue;
            };
            let Some((parent, command)) = rest.trim_start().split_once(char::is_whitespace) else {
                continue;
            };
            let (Ok(pid), Ok(parent)) = (pid.parse::<u32>(), parent.parse::<u32>()) else {
                continue;
            };
            table.parent.insert(pid, parent);
            table.command.insert(pid, command.trim_start().to_owned());
        }
        Some(table)
    }

    /// The descendants of `root`, nearest first.
    fn descendants(&self, root: u32) -> Vec<u32> {
        let mut found = Vec::new();
        let mut stack = vec![root];
        while let Some(parent) = stack.pop() {
            for (&pid, &ppid) in &self.parent {
                if ppid == parent && pid != root && !found.contains(&pid) {
                    found.push(pid);
                    stack.push(pid);
                }
            }
        }
        found
    }

    /// The first descendant that runs a nested Cargo build.
    fn nested_build(&self, root: u32) -> Option<(u32, String)> {
        self.descendants(root).into_iter().find_map(|pid| {
            let command = self.command.get(&pid)?;
            (is_nested_cargo(command) && has_live_build_arguments(pid, command))
                .then(|| (pid, command.clone()))
        })
    }
}

// A process can exit between the snapshot and the argument read.
#[cfg(target_os = "linux")]
fn has_live_build_arguments(pid: u32, command: &str) -> bool {
    std::fs::read(format!("/proc/{pid}/cmdline")).is_ok_and(|args| {
        let mut argv = args.split(|byte| *byte == 0);
        let live = argv.next().is_some_and(|name| !name.is_empty());
        let cargo = Path::new(command).file_name() == Some(OsStr::new("cargo"));
        live && (!cargo
            || argv
                .next()
                .is_some_and(|arg| !arg.is_empty() && arg != b"locate-project"))
    })
}

// The workspace location query uses no Cargo build inputs.
#[cfg(all(unix, not(target_os = "linux")))]
fn has_live_build_arguments(pid: u32, command: &str) -> bool {
    let Ok(output) = Command::new("ps")
        .args(["-ww", "-p", &pid.to_string(), "-o", "args="])
        .output()
    else {
        return false;
    };
    let line = String::from_utf8_lossy(&output.stdout);
    let line = line.trim();
    if !output.status.success() || line.is_empty() {
        return false;
    }
    let cargo = Path::new(command).file_name() == Some(OsStr::new("cargo"));
    let args = line
        .strip_prefix(command)
        .and_then(|tail| tail.strip_prefix(char::is_whitespace));
    let first = args.map_or_else(
        || line.split_whitespace().nth(1),
        |args| args.split_whitespace().next(),
    );
    !cargo || first.is_some_and(|arg| arg != "locate-project")
}

/// Return true when a process command names a nested Cargo build.
///
/// `cargo` and its subcommands (`cargo-clippy`, ...) wait on the build inputs.
/// A bare `rustc` does not take that lock: rustdoc starts `rustc` children
/// while it compiles doctests, so they are not a nested build (issue #1518).
#[cfg(unix)]
#[must_use]
pub fn is_nested_cargo(command: &str) -> bool {
    let name = Path::new(command)
        .file_name()
        .and_then(OsStr::to_str)
        .unwrap_or(command);
    name == "cargo" || name.starts_with("cargo-")
}

/// Stop the rustdoc child and every descendant it started.
#[cfg(unix)]
fn kill_tree(root: u32, table: &ProcessTable) -> std::io::Result<()> {
    let mut command = Command::new("kill");
    command.arg("-KILL");
    for pid in table.descendants(root).into_iter().chain([root]) {
        command.arg(pid.to_string());
    }
    command.status().map(|_| ())
}

/// Choose the real rustdoc from the environment.
///
/// `inherited` is `EWE_RUSTDOC_REAL`, which an outer runner already resolved.
/// `rustdoc` is `RUSTDOC`. Skip `rustdoc` when it points at this binary: a
/// nested run inherits the wrapper path there, and running it again would
/// recurse forever.
#[must_use]
pub fn resolve_real_rustdoc(
    inherited: Option<OsString>,
    rustdoc: Option<OsString>,
    wrapper: &Path,
) -> Option<OsString> {
    if let Some(value) = inherited.filter(|value| !value.is_empty()) {
        return Some(value);
    }
    rustdoc
        .filter(|value| !value.is_empty())
        .filter(|value| Path::new(value) != wrapper)
}

fn lock_timeout() -> Duration {
    env::var(LOCK_TIMEOUT)
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|seconds| *seconds > 0)
        .map_or(
            Duration::from_secs(DEFAULT_LOCK_TIMEOUT_SECONDS),
            Duration::from_secs,
        )
}

/// The build-unit directories that the rustdoc command reads.
///
/// A unit directory ends in `build/<package>/<hash>`. Accept only paths under
/// a `build` directory, so a stray `-L` path cannot lock an unrelated folder.
#[must_use]
pub fn unit_dirs(args: &[OsString]) -> Vec<PathBuf> {
    let mut units = BTreeSet::new();
    let mut index = 0;
    while index < args.len() {
        let text = args[index].to_string_lossy();
        let value = if text == "--extern" || text == "-L" {
            index += 1;
            args.get(index)
                .map(|value| value.to_string_lossy().into_owned())
        } else if let Some(rest) = text.strip_prefix("--extern") {
            rest.strip_prefix('=').map(str::to_owned)
        } else {
            text.strip_prefix("-L")
                .map(|rest| rest.strip_prefix('=').unwrap_or(rest).to_owned())
        };
        if let Some(value) = value {
            if let Some(unit) = unit_of_extern(&value).or_else(|| unit_of_search_path(&value)) {
                units.insert(unit);
            }
        }
        index += 1;
    }
    units.into_iter().collect()
}

fn unit_of_extern(value: &str) -> Option<PathBuf> {
    let path = Path::new(value.split_once('=').map_or(value, |(_, path)| path));
    unit_of_out_dir(path.parent()?)
}

fn unit_of_search_path(value: &str) -> Option<PathBuf> {
    let path = Path::new(value.strip_prefix("dependency=")?);
    if path.file_name()? != "out" {
        return None;
    }
    unit_of_out_dir(path)
}

/// `out` is the unit's output directory. Its parent is the unit directory.
fn unit_of_out_dir(out: &Path) -> Option<PathBuf> {
    if out.file_name()? != "out" {
        return None;
    }
    let unit = out.parent()?;
    // Require `<...>/build/<package>/<hash>`.
    let package = unit.parent()?;
    if package.parent()?.file_name()? != "build" {
        return None;
    }
    Some(unit.to_path_buf())
}

/// Take the locks for every input of a doc-test: a shared lock on each build
/// directory and an exclusive lock on each build unit. The process wrapper
/// calls this before it runs rustdoc, and the test suite calls it to prove that
/// a second holder waits. This is a blocking boundary of the wrapper process.
///
/// # Errors
/// Returns a message when a lock file cannot be opened or the timeout expires.
pub fn lock_inputs(units: &[PathBuf], timeout: Duration) -> Result<Vec<File>, String> {
    let build_dirs: BTreeSet<PathBuf> = units
        .iter()
        .filter_map(|unit| build_dir_of_unit(unit))
        .collect();
    let mut requests: Vec<(PathBuf, bool)> = Vec::new();
    for dir in &build_dirs {
        requests.push((dir.join(".cargo-build-lock"), true));
    }
    for unit in units {
        requests.push((unit.join(".lock"), false));
    }
    requests.sort();
    if requests.is_empty() {
        return Ok(Vec::new());
    }
    let deadline = Instant::now().checked_add(timeout);
    let mut backoff = Duration::from_millis(20);
    loop {
        match try_lock_all(&requests) {
            Ok(files) => return Ok(files),
            Err(LockAttempt::Busy) => {}
            Err(LockAttempt::Failed(error)) => return Err(error),
        }
        if deadline.is_some_and(|deadline| Instant::now() >= deadline) {
            return Err(format!(
                "timed out after {} seconds waiting for {} Cargo build inputs",
                timeout.as_secs(),
                requests.len()
            ));
        }
        sleep(backoff);
        backoff = (backoff * 2).min(Duration::from_millis(500));
    }
}

/// The build directory of a unit is the directory that holds `build/`.
fn build_dir_of_unit(unit: &Path) -> Option<PathBuf> {
    let build = unit.parent()?.parent()?;
    if build.file_name()? != "build" {
        return None;
    }
    Some(build.parent()?.to_path_buf())
}

enum LockAttempt {
    Busy,
    Failed(String),
}

fn try_lock_all(requests: &[(PathBuf, bool)]) -> Result<Vec<File>, LockAttempt> {
    let mut files = Vec::with_capacity(requests.len());
    for (path, shared) in requests {
        let file = match OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
        {
            Ok(file) => file,
            // A unit directory that another Cargo process removed needs no lock.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(LockAttempt::Failed(format!(
                    "cannot open {}: {error}",
                    path.display()
                )))
            }
        };
        let outcome = if *shared {
            file.try_lock_shared()
        } else {
            file.try_lock()
        };
        match outcome {
            Ok(()) => files.push(file),
            Err(TryLockError::WouldBlock) => return Err(LockAttempt::Busy),
            Err(TryLockError::Error(error)) => {
                return Err(LockAttempt::Failed(format!(
                    "cannot lock {}: {error}",
                    path.display()
                )))
            }
        }
    }
    Ok(files)
}
