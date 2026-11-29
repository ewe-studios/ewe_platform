//! Stage application-owned bindings and libraries in their declared native module.
use foundation_tasks::{ProcessCommand, TaskContext, TaskError, TaskResult};
use foundation_ui_project::application::{AndroidProject, AppleProject, NativeLibrary};
use std::{
    fs,
    io::{self, Write},
    path::Path,
};

fn native_cargo(directory: &Path) -> ProcessCommand {
    ProcessCommand::new("cargo")
        .current_dir(directory)
        .env_remove("EWE_RESOURCE_TARGET")
        .env_remove("EWE_RESOURCE_DEST")
        .env_remove("EWE_RESOURCE_PAYLOAD")
        .env_remove("EWE_RESOURCE_RECEIPT")
        .env_remove("EWE_LAUNCH_DEST")
}

async fn bindings(
    ctx: &TaskContext,
    root: &Path,
    lib: &NativeLibrary,
    language: &str,
    out: &Path,
) -> TaskResult {
    let project = root.join(&lib.directory);
    let command = native_cargo(&project).args([
        "build",
        "--features",
        "bindgen",
        "--message-format=json-render-diagnostics",
    ]);
    let generator = super::super::output::artifact(
        ctx,
        command.clone().args(["--bin", &lib.bindings_bin]),
        &lib.bindings_bin,
        &[],
    )
    .await?;
    let artifact = super::super::output::artifact(
        ctx,
        command.arg("--lib"),
        &lib.library,
        &[std::env::consts::DLL_SUFFIX],
    )
    .await?;
    ctx.exec(
        ProcessCommand::new(generator)
            .current_dir(&project)
            .args(["generate", "--library"])
            .arg(artifact)
            .args([
                "--crate",
                &lib.package,
                "--language",
                language,
                "--no-format",
                "--out-dir",
            ])
            .arg(out),
    )
    .await?;
    Ok(())
}

pub(super) async fn android(
    ctx: &TaskContext,
    root: &Path,
    app: &AndroidProject,
    lib: &NativeLibrary,
    release: bool,
) -> TaskResult {
    let targets = &app.architectures;
    for abi in targets {
        if !matches!(abi.as_str(), "armeabi-v7a" | "arm64-v8a" | "x86" | "x86_64") {
            return Err(TaskError::operation(format!(
                "Unsupported Android architecture {abi}"
            )));
        }
    }
    let module = root.join(&app.directory).join(&app.module);
    let temp = tempfile::tempdir_in(&module).map_err(TaskError::operation)?;
    let output = temp.path().join("generated");
    bindings(ctx, root, lib, "kotlin", &output.join("kotlin")).await?;
    let staged_libraries = temp.path().join("libraries");
    let directory = root.join(&lib.directory);
    let mut cmd = native_cargo(&directory).args(["ndk", "--platform", "26"]);
    for abi in targets {
        cmd = cmd.arg("-t").arg(abi);
    }
    cmd = cmd
        .env_remove("CARGO_NDK_OUTPUT_PATH")
        .arg("-o")
        .arg(&staged_libraries)
        .args(["build", "--lib"]);
    if release {
        cmd = cmd.arg("--release");
    }
    ctx.exec(cmd).await?;
    let profile = if release { "release" } else { "debug" };
    for abi in targets {
        let name = format!("lib{}.so", lib.library);
        let out = output.join("jniLibs").join(abi);
        fs::create_dir_all(&out).map_err(TaskError::operation)?;
        fs::copy(staged_libraries.join(abi).join(&name), out.join(name))
            .map_err(TaskError::operation)?;
    }
    let env = ctx.require::<crate::tasks::NativeBuildEnv>()?;
    let destination = if env.android_build_type_staging {
        module.join("build/generated/ewe-native").join(profile)
    } else {
        module.join("generated")
    };
    super::super::staging::replace(&output, &destination, &env.temporary_dir)
        .map_err(TaskError::operation)
}
pub(super) async fn apple(
    ctx: &TaskContext,
    root: &Path,
    app: &AppleProject,
    lib: &NativeLibrary,
    release: bool,
) -> TaskResult {
    let dir = root.join(&app.directory);
    let temp = tempfile::tempdir_in(&dir).map_err(TaskError::operation)?;
    let output = temp.path().join("generated");
    let raw = temp.path().join("bindings");
    bindings(ctx, root, lib, "swift", &raw).await?;
    let headers = output.join(&lib.swift_ffi);
    fs::create_dir_all(&headers).map_err(TaskError::operation)?;
    for (src, dest) in [
        (
            format!("{}.h", lib.swift_ffi),
            format!("{}.h", lib.swift_ffi),
        ),
        (
            format!("{}.modulemap", lib.swift_ffi),
            "module.modulemap".into(),
        ),
    ] {
        fs::copy(raw.join(src), headers.join(dest)).map_err(TaskError::operation)?;
    }
    let file = format!("{}.swift", lib.swift_module);
    let mut swift = fs::File::create(output.join(&file)).map_err(TaskError::operation)?;
    swift
        .write_all(b"import EweCore\nimport EweCoreFFI\n")
        .map_err(TaskError::operation)?;
    io::copy(
        &mut fs::File::open(raw.join(file)).map_err(TaskError::operation)?,
        &mut swift,
    )
    .map_err(TaskError::operation)?;
    let simulator = match std::env::consts::ARCH {
        "aarch64" => "aarch64-apple-ios-sim",
        "x86_64" => "x86_64-apple-ios",
        other => {
            return Err(TaskError::operation(format!(
                "Unsupported Apple host architecture: {other}"
            )));
        }
    };
    let mut assemble = ProcessCommand::new("xcodebuild").arg("-create-xcframework");
    for slice in ["aarch64-apple-ios", simulator] {
        let mut cmd = native_cargo(&root.join(&lib.directory))
            .env("IPHONEOS_DEPLOYMENT_TARGET", "17.0")
            .args([
                "build",
                "--lib",
                "--target",
                slice,
                "--message-format=json-render-diagnostics",
            ]);
        if release {
            cmd = cmd.arg("--release");
        }
        let library = super::super::output::artifact(ctx, cmd, &lib.library, &[".a"]).await?;
        let staged = temp.path().join(slice);
        fs::create_dir_all(&staged).map_err(TaskError::operation)?;
        let staged = staged.join(format!("lib{}.a", lib.library));
        fs::copy(library, &staged).map_err(TaskError::operation)?;
        assemble = assemble.arg("-library").arg(staged);
    }
    ctx.exec(
        assemble
            .arg("-output")
            .arg(output.join(format!("{}.xcframework", lib.swift_ffi))),
    )
    .await?;
    super::super::staging::replace(
        &output,
        &dir.join("generated"),
        &ctx.require::<crate::tasks::NativeBuildEnv>()?.temporary_dir,
    )
    .map_err(TaskError::operation)
}
