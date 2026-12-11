use super::{output::query, NativeBuildEnv};
use clap::Args;
use foundation_tasks::{ProcessCommand, TaskContext, TaskError, TaskResult};
use std::{
    collections::BTreeMap,
    ffi::OsString,
    path::{Path, PathBuf},
};

#[derive(Args)]
pub(super) struct BuildAndroid {}

/// One Cargo library and the Gradle modules that consume its Android artifacts.
pub struct Library<'a> {
    pub package: &'a str,
    pub library: &'a str,
    pub arguments: &'a [&'a str],
    pub destinations: Vec<PathBuf>,
}
impl Library<'_> {
    #[must_use]
    pub fn framework() -> Self {
        Self {
            package: "foundation_ui_native",
            library: "foundation_ui_native",
            arguments: &[],
            destinations: vec!["mobile/android/binding/src/main/jniLibs".into()],
        }
    }
}
pub(super) async fn build(ctx: TaskContext, _: BuildAndroid) -> TaskResult {
    let root = ctx.require::<NativeBuildEnv>()?.root().await?;
    build_at(&ctx, &root, &[Library::framework()]).await
}

/// Build each supplied library and stage its two supported Android architectures.
///
/// # Errors
/// Returns a tool or artifact staging error.
pub async fn build_at(ctx: &TaskContext, root: &Path, packages: &[Library<'_>]) -> TaskResult {
    let environment = read_environment(ctx, root).await?;
    ctx.exec(build_command(root, "rustup", &environment).args([
        "target",
        "add",
        "aarch64-linux-android",
        "x86_64-linux-android",
    ]))
    .await?;
    let _lock = super::output::lock_cargo_artifacts(ctx, root).await?;
    let temporary = ctx.require::<NativeBuildEnv>()?.temporary_dir.clone();
    let stage = blocking::unblock(move || tempfile::tempdir_in(temporary))
        .await
        .map_err(TaskError::operation)?;
    for (index, library) in packages.iter().enumerate() {
        let source = stage.path().join(index.to_string());
        compile(ctx, root, &source, library, &environment).await?;
        let destinations = library
            .destinations
            .iter()
            .map(|p| root.join(p))
            .collect::<Vec<_>>();
        let name = library.library.to_owned();
        blocking::unblock(move || {
            for target in destinations {
                install(&source, &target, &name)?;
            }
            Ok::<(), TaskError>(())
        })
        .await?;
    }
    blocking::unblock(move || stage.close())
        .await
        .map_err(TaskError::operation)
}

async fn read_environment(
    ctx: &TaskContext,
    root: &Path,
) -> Result<Vec<(OsString, OsString)>, TaskError> {
    let env = ctx.require::<NativeBuildEnv>()?;
    let home = env.home.clone().ok_or(TaskError::MissingService("HOME"))?;
    let (android, ndk, path) = if let Some(sdk) = &env.android_sdk {
        sdk.clone()
    } else {
        let bytes = query(
            ctx,
            ProcessCommand::new("mise")
                .current_dir(root)
                .args(["env", "--json"]),
        )
        .await?;
        let variables: BTreeMap<String, String> =
            serde_json::from_slice(&bytes).map_err(TaskError::operation)?;
        let require = |key| {
            variables
                .get(key)
                .cloned()
                .ok_or_else(|| TaskError::operation(format!("mise did not provide {key}")))
        };
        let path = require("PATH")?;
        let android = require("ANDROID_HOME")?;
        let ndk = Path::new(&android)
            .join("ndk")
            .join(require("ANDROID_NDK")?);
        (android.into(), ndk.into_os_string(), path.into())
    };
    let temp = env.temporary_dir.as_os_str().to_owned();
    let mut environment = vec![
        ("HOME".into(), home),
        ("PATH".into(), path),
        ("TMPDIR".into(), temp),
        ("ANDROID_HOME".into(), android),
        ("ANDROID_NDK_HOME".into(), ndk),
    ];
    environment.extend(env.cargo_environment.iter().cloned());
    Ok(environment)
}

pub(super) fn target_triple(abi: &str) -> Result<&'static str, TaskError> {
    match abi {
        "armeabi-v7a" => Ok("armv7-linux-androideabi"),
        "arm64-v8a" => Ok("aarch64-linux-android"),
        "x86" => Ok("i686-linux-android"),
        "x86_64" => Ok("x86_64-linux-android"),
        _ => Err(TaskError::operation(format!(
            "Unsupported Android architecture {abi}"
        ))),
    }
}

pub(super) async fn cargo_for_abi(
    ctx: &TaskContext,
    base: ProcessCommand,
    abi: &str,
) -> Result<ProcessCommand, TaskError> {
    // Cargo NDK consumes Cargo artifact messages. Use its environment with Cargo directly.
    let triple = target_triple(abi)?;
    let settings = query(
        ctx,
        base.clone()
            .args(["ndk-env", "--platform", "26", "-t", abi, "--json"]),
    )
    .await?;
    let settings: BTreeMap<String, String> =
        serde_json::from_slice(&settings).map_err(TaskError::operation)?;
    // Cargo NDK 4.1.2 exports itself as the linker but omits its private linker inputs.
    let clang = settings
        .get("CLANG_PATH")
        .ok_or_else(|| TaskError::operation("Cargo NDK did not report CLANG_PATH"))?;
    let flag_key = format!("CFLAGS_{triple}");
    let target = settings
        .get(&flag_key)
        .ok_or_else(|| TaskError::operation(format!("Cargo NDK did not report {flag_key}")))?;
    let mut command = base
        .env("_CARGO_NDK_LINK_CLANG", clang.as_str())
        .env("_CARGO_NDK_LINK_TARGET", target.as_str())
        .args([
            "build",
            "--target",
            triple,
            "--lib",
            "--message-format=json-render-diagnostics",
        ]);
    for (name, value) in settings {
        command = command.env(name, value);
    }
    Ok(command)
}

fn build_command(
    root: &Path,
    program: &str,
    environment: &[(OsString, OsString)],
) -> ProcessCommand {
    let mut command = ProcessCommand::new(program).current_dir(root).env_clear();
    for (name, value) in environment {
        command = command.env(name, value);
    }
    command
}

async fn compile(
    ctx: &TaskContext,
    root: &Path,
    stage: &Path,
    library: &Library<'_>,
    environment: &[(OsString, OsString)],
) -> TaskResult {
    for abi in ["arm64-v8a", "x86_64"] {
        let base = build_command(root, "cargo", environment).env_remove("CARGO_NDK_OUTPUT_PATH");
        let command = cargo_for_abi(ctx, base, abi)
            .await?
            .args(["--locked", "-p", library.package, "--release"])
            // Older callers can include the selector already set by cargo_for_abi.
            .args(
                library
                    .arguments
                    .iter()
                    .copied()
                    .filter(|argument| *argument != "--lib"),
            );
        let library_file = super::output::artifact(ctx, command, library.library, &[".so"]).await?;
        let output = stage.join(abi);
        std::fs::create_dir_all(&output).map_err(TaskError::operation)?;
        std::fs::copy(
            &library_file,
            output.join(format!("lib{}.so", library.library)),
        )
        .map_err(|error| {
            TaskError::operation(format!(
                "Missing Android library {}: {error}",
                library_file.display()
            ))
        })?;
    }
    Ok(())
}

fn install(source: &Path, output: &Path, library: &str) -> TaskResult {
    let name = format!("lib{library}.so");
    let libraries = [
        "foundation_ui_native",
        "foundation_nativeapis",
        "foundation_ui_connectrpc",
    ];
    for abi in ["arm64-v8a", "x86_64"] {
        let destination = output.join(abi);
        std::fs::create_dir_all(&destination).map_err(TaskError::operation)?;
        let artifact = source.join(abi).join(&name);
        let mut temporary =
            tempfile::NamedTempFile::new_in(&destination).map_err(TaskError::operation)?;
        let mut input = std::fs::File::open(&artifact).map_err(|error| {
            TaskError::operation(format!(
                "Missing Android library {}: {error}",
                artifact.display()
            ))
        })?;
        std::io::copy(&mut input, &mut temporary).map_err(TaskError::operation)?;
        temporary
            .persist(destination.join(&name))
            .map_err(TaskError::operation)?;
        for obsolete in libraries
            .into_iter()
            .filter(|candidate| *candidate != library)
        {
            let path = destination.join(format!("lib{obsolete}.so"));
            match std::fs::remove_file(path) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(TaskError::operation(error)),
            }
        }
    }
    Ok(())
}
