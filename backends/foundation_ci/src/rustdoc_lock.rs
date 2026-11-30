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
//! LIMIT: a doc-test that starts its own Cargo build in the same target waits
//! for the shared lock that its wrapper holds (#1463). Keep such coverage in an
//! integration test.

use std::{
    collections::BTreeSet,
    env,
    ffi::{OsStr, OsString},
    fs::{File, OpenOptions, TryLockError},
    path::{Path, PathBuf},
    process::{Command, ExitCode},
    thread::sleep,
    time::{Duration, Instant},
};

/// The real rustdoc path. The runner sets it, and its presence switches this
/// binary into wrapper mode.
pub const REAL_RUSTDOC: &str = "EWE_RUSTDOC_REAL";
/// The longest wait for the build-unit locks, in seconds.
pub const LOCK_TIMEOUT: &str = "EWE_RUSTDOC_LOCK_TIMEOUT_SECS";
/// The default lock wait when the runner does not set the timeout.
pub const DEFAULT_LOCK_TIMEOUT_SECONDS: u64 = 600;
/// The exit code when the locks cannot be taken in time.
const LOCK_TIMEOUT_EXIT: u8 = 97;

/// Return true when Cargo starts this binary as the rustdoc wrapper.
///
/// The arguments decide, not the environment: a test child inherits the
/// environment, and a nested `foundation-ci` call must still run its own
/// subcommand. Cargo starts rustdoc with `--crate-name`, `--crate-type` or
/// `--test`, or with `-vV` for its version.
#[must_use]
pub fn is_wrapper_invocation() -> bool {
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    looks_like_rustdoc(&args)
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
    let args: Vec<OsString> = env::args_os().skip(1).collect();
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
    let code = run_rustdoc(&real, &args);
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

fn run_rustdoc(real: &OsStr, args: &[OsString]) -> ExitCode {
    match Command::new(real).args(args).status() {
        Ok(status) => status
            .code()
            .and_then(|code| u8::try_from(code).ok())
            .map_or(ExitCode::FAILURE, ExitCode::from),
        Err(error) => {
            eprintln!(
                "foundation-ci: cannot run rustdoc {}: {error}",
                Path::new(real).display()
            );
            ExitCode::FAILURE
        }
    }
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
