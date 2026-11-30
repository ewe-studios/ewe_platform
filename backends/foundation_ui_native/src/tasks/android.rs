use super::{output, NativeBuildEnv};
use clap::Args;
use foundation_tasks::{ProcessCommand, TaskContext, TaskError, TaskResult};
use std::{
    collections::BTreeMap,
    ffi::OsString,
    path::{Path, PathBuf},
};

/// The Android API level that every native library links against.
const ANDROID_PLATFORM: &str = "26";

/// The two Android architectures the framework stages.
const ARCHITECTURES: [(&str, &str); 2] = [
    ("arm64-v8a", "aarch64-linux-android"),
    ("x86_64", "x86_64-linux-android"),
];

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
    // Read the configured Cargo output directory before the child environment
    // is cleared. One absolute value serves every library and application, so
    // the builds share a configured target and create no project-local one.
    let configured = ctx
        .require::<NativeBuildEnv>()?
        .cargo_target_dir()
        .map(|dir| {
            if dir.is_absolute() {
                dir.to_owned()
            } else {
                root.join(dir)
            }
        });
    ctx.exec(ProcessCommand::new("mise").current_dir(root).args([
        "exec",
        "--",
        "rustup",
        "target",
        "add",
        "aarch64-linux-android",
        "x86_64-linux-android",
    ]))
    .await?;
    let stage = blocking::unblock(tempfile::tempdir)
        .await
        .map_err(TaskError::operation)?;
    for (index, library) in packages.iter().enumerate() {
        let target = configured
            .clone()
            .unwrap_or_else(|| stage.path().join(index.to_string()));
        let artifacts = compile(
            ctx,
            root,
            &target,
            library.package,
            library.arguments,
            &environment,
        )
        .await?;
        let destinations = library
            .destinations
            .iter()
            .map(|p| root.join(p))
            .collect::<Vec<_>>();
        let name = library.library.to_owned();
        blocking::unblock(move || {
            for target in destinations {
                install(&artifacts, &target, &name)?;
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
    let bytes = output::query(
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
    let env = ctx.require::<NativeBuildEnv>()?;
    let home = env.home.clone().ok_or(TaskError::MissingService("HOME"))?;
    let path = require("PATH")?;
    let android = require("ANDROID_HOME")?;
    let ndk = Path::new(&android)
        .join("ndk")
        .join(require("ANDROID_NDK")?);
    let temp = env.temporary_dir.as_os_str().to_owned();
    Ok(vec![
        ("HOME".into(), home),
        ("PATH".into(), path.into()),
        ("TMPDIR".into(), temp),
        ("ANDROID_HOME".into(), android.into()),
        ("ANDROID_NDK_HOME".into(), ndk.into_os_string()),
    ])
}

async fn compile(
    ctx: &TaskContext,
    root: &Path,
    target: &Path,
    package: &str,
    flags: &[&str],
    environment: &[(OsString, OsString)],
) -> Result<Vec<PathBuf>, TaskError> {
    let mut artifacts = Vec::new();
    for (abi, triple) in ARCHITECTURES {
        let mut base = ProcessCommand::new("cargo")
            .current_dir(root)
            .env_clear()
            .env_remove("CARGO_NDK_OUTPUT_PATH");
        for (name, value) in environment {
            base = base.env(name, value);
        }
        let command = cargo_for_abi(ctx, base, target, package, flags, abi, triple).await?;
        // The compiler names every artifact, so a configured target directory
        // does not change how the library is found.
        artifacts.extend(output::artifacts(ctx, command, package, &[".so"]).await?);
    }
    Ok(artifacts)
}

/// Build the Cargo command for one Android architecture.
///
/// Cargo NDK 4.1.2 reads Cargo's artifact messages and never prints the
/// artifact events again. Ask it for the NDK toolchain environment instead,
/// then run Cargo directly so the artifact messages reach the task.
async fn cargo_for_abi(
    ctx: &TaskContext,
    base: ProcessCommand,
    target: &Path,
    package: &str,
    flags: &[&str],
    abi: &str,
    triple: &str,
) -> Result<ProcessCommand, TaskError> {
    let bytes = output::query(
        ctx,
        base.clone().args([
            "ndk-env",
            "--platform",
            ANDROID_PLATFORM,
            "-t",
            abi,
            "--json",
        ]),
    )
    .await?;
    let settings: BTreeMap<String, String> =
        serde_json::from_slice(&bytes).map_err(TaskError::operation)?;
    // Cargo NDK acts as the linker and keeps its private inputs out of the
    // environment report. Pass back the Clang binary and target it needs, and
    // the 16 KiB page alignment it applies to each 64-bit NDK 27 output.
    let clang = settings
        .get("CLANG_PATH")
        .ok_or_else(|| TaskError::operation("Cargo NDK did not report CLANG_PATH"))?;
    let flag_key = format!("CFLAGS_{triple}");
    let clang_target = settings
        .get(&flag_key)
        .ok_or_else(|| TaskError::operation(format!("Cargo NDK did not report {flag_key}")))?;
    let mut command = base
        .env("_CARGO_NDK_LINK_CLANG", clang)
        .env("_CARGO_NDK_LINK_TARGET", clang_target)
        .env("_CARGO_NDK_LDFLAGS", "-Wl,-z,max-page-size=16384")
        .args([
            "build",
            "--locked",
            "-p",
            package,
            "--release",
            "--target",
            triple,
            "--target-dir",
        ])
        .arg(target)
        .arg("--message-format=json-render-diagnostics")
        .args(flags.iter().copied());
    for (name, value) in settings {
        command = command.env(name, value);
    }
    Ok(command)
}

fn install(artifacts: &[PathBuf], output: &Path, library: &str) -> TaskResult {
    let name = format!("lib{library}.so");
    let libraries = [
        "foundation_ui_native",
        "foundation_nativeapis",
        "foundation_ui_connectrpc",
    ];
    for (abi, triple) in ARCHITECTURES {
        let artifact = artifacts
            .iter()
            .find(|path| {
                path.components()
                    .any(|component| component.as_os_str().to_str() == Some(triple))
            })
            .ok_or_else(|| {
                TaskError::operation(format!("Cargo produced no {triple} library for {library}"))
            })?;
        let destination = output.join(abi);
        std::fs::create_dir_all(&destination).map_err(TaskError::operation)?;
        let mut temporary =
            tempfile::NamedTempFile::new_in(&destination).map_err(TaskError::operation)?;
        let mut input = std::fs::File::open(artifact).map_err(|error| {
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
