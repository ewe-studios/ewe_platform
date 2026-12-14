//! Build caller-owned Swift sources and package Rust libraries for Swift.

use super::super::{apple, bindings, staging, NativeBuildEnv};
use foundation_tasks::{ProcessCommand, TaskContext, TaskError, TaskResult};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

/// Compile Swift sources into an executable. Relative paths use `project`.
#[derive(Debug)]
pub struct SwiftBuild<'a> {
    /// Working directory for the compiler.
    pub project: &'a Path,
    /// Swift source files passed to the compiler.
    pub sources: &'a [PathBuf],
    /// Swift module name.
    pub module: &'a str,
    /// Optional Swift target triple.
    pub target: Option<&'a str>,
    /// Optional Apple software development kit (SDK) name, such as `iphonesimulator`.
    pub sdk: Option<&'a str>,
    /// Destination executable.
    pub output: &'a Path,
}

impl SwiftBuild<'_> {
    /// Compile the sources with the selected Swift toolchain.
    ///
    /// # Errors
    /// Returns context, file, and compiler errors.
    pub async fn run(&self, ctx: &TaskContext) -> TaskResult {
        let env = ctx.require::<NativeBuildEnv>()?;
        let mut command = if let Some(sdk) = self.sdk {
            env.apple_command(self.project, "xcrun")
                .args(["--sdk", sdk, "swiftc"])
        } else if cfg!(target_os = "macos") {
            env.apple_command(self.project, "xcrun").arg("swiftc")
        } else {
            ProcessCommand::new("swiftc").current_dir(self.project)
        };
        if let Some(target) = self.target {
            command = command.args(["-target", target]);
        }
        let project = self.project.to_owned();
        let requested = self.output.to_owned();
        let (output, stage) = blocking::unblock(move || {
            let output = project.canonicalize()?.join(requested);
            let parent = output
                .parent()
                .ok_or_else(|| io::Error::other("Specify an executable output path"))?;
            fs::create_dir_all(parent)?;
            let stage = tempfile::tempdir_in(parent)?;
            Ok::<_, io::Error>((output, stage))
        })
        .await
        .map_err(TaskError::operation)?;
        let staged = stage.path().join("executable");
        ctx.exec(
            command
                .args(["-module-name", self.module, "-o"])
                .arg(&staged)
                .args(self.sources.iter().map(|source| source.as_os_str())),
        )
        .await?;
        blocking::unblock(move || {
            fs::rename(staged, output)?;
            stage.close()
        })
        .await
        .map_err(TaskError::operation)
    }
}

/// One Rust component whose generated headers share the framework module.
#[derive(Debug)]
pub struct SwiftBinding<'a> {
    /// Rust crate name in the `UniFFI` metadata.
    pub crate_name: &'a str,
    /// Name of the generated Swift source file without its extension.
    pub module: &'a str,
    /// Name of the generated C header without its extension.
    pub header: &'a str,
    /// Swift modules to import before the generated source.
    pub imports: &'a [&'a str],
}

/// Package a prebuilt Rust archive and its `UniFFI` metadata for Swift.
/// Relative paths use `project`.
#[derive(Debug)]
pub struct RustSwiftFramework<'a> {
    /// Project directory that supplies the `UniFFI` configuration.
    pub project: &'a Path,
    /// Path to a `UniFFI` generator built without automatic Cargo metadata.
    pub generator: &'a Path,
    /// Global `UniFFI` configuration that supplies the Rust component roots.
    pub generator_config: &'a Path,
    /// Dynamic Rust library with `UniFFI` metadata.
    pub metadata_library: &'a Path,
    /// Static Rust library for the corresponding Apple target.
    pub archive: &'a Path,
    /// Framework and C module name.
    pub module: &'a str,
    /// Rust components to generate and include.
    pub bindings: &'a [SwiftBinding<'a>],
    /// Dedicated directory to replace with the framework and Swift sources.
    pub output: &'a Path,
}

impl RustSwiftFramework<'_> {
    /// Generate Swift sources and package the Rust library with Xcode.
    ///
    /// Cargo build scripts can pass artifacts from Cargo's dependency graph.
    /// This task does not run a nested Cargo build.
    ///
    /// # Errors
    /// Returns errors for invalid module names, missing files, and failed tools.
    pub async fn run(&self, ctx: &TaskContext) -> TaskResult {
        let env = ctx.require::<NativeBuildEnv>()?;
        identifier(self.module)?;
        if self.bindings.is_empty() {
            return Err(TaskError::operation("Specify at least one Swift binding"));
        }
        for binding in self.bindings {
            identifier(binding.module)?;
            identifier(binding.header)?;
            for module in binding.imports {
                identifier(module)?;
            }
        }
        let project = self.project.to_owned();
        let absolute = blocking::unblock(move || project.canonicalize())
            .await
            .map_err(TaskError::operation)?;
        let output = absolute.join(self.output);
        let project = absolute.clone();
        let (output, locks, stage) = blocking::unblock(move || stage_output(&output, &project))
            .await
            .map_err(TaskError::operation)?;
        let products = stage.path().join("products");
        let headers = stage.path().join("headers");
        let dirs = [products.clone(), headers.clone()];
        blocking::unblock(move || dirs.iter().try_for_each(fs::create_dir))
            .await
            .map_err(TaskError::operation)?;

        let mut module_map = format!("module {} {{\n", self.module);
        for (index, binding) in self.bindings.iter().enumerate() {
            let generated = stage.path().join(format!("binding-{index}"));
            ctx.exec(
                bindings::generate_command(
                    &absolute,
                    &absolute.join(self.generator),
                    &absolute.join(self.metadata_library),
                    "swift",
                    &generated,
                )
                .args(["--metadata-no-deps", "--crate", binding.crate_name])
                .arg("--config")
                .arg(absolute.join(self.generator_config)),
            )
            .await?;
            let header = format!("{}.h", binding.header);
            module_map.push_str("  header \"");
            module_map.push_str(&header);
            module_map.push_str("\"\n");
            let to_header = headers.join(&header);
            let source = format!("{}.swift", binding.module);
            let to_source = products.join(&source);
            let imports = binding.imports.join("\nimport ");
            blocking::unblock(move || {
                fs::copy(generated.join(header), to_header)?;
                let mut file = fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(to_source)?;
                if !imports.is_empty() {
                    writeln!(file, "import {imports}")?;
                }
                io::copy(&mut fs::File::open(generated.join(source))?, &mut file)?;
                Ok::<(), io::Error>(())
            })
            .await
            .map_err(TaskError::operation)?;
        }
        module_map.push_str("  export *\n}\n");
        let module_map_path = headers.join("module.modulemap");
        let archive = absolute.join(self.archive);
        let staged_archive = stage.path().join(format!("lib{}.a", self.module));
        let library = staged_archive.clone();
        blocking::unblock(move || {
            fs::write(module_map_path, module_map)?;
            fs::hard_link(&archive, &library).or_else(|_| fs::copy(archive, library).map(drop))
        })
        .await
        .map_err(TaskError::operation)?;
        let framework = products.join(format!("{}.xcframework", self.module));
        ctx.exec(apple::framework_command(
            &env,
            &absolute,
            [staged_archive.as_path()],
            &headers,
            &framework,
        ))
        .await?;
        blocking::unblock(move || {
            staging::replace(&products, &output, &locks)?;
            stage.close()
        })
        .await
        .map_err(TaskError::operation)
    }
}

fn stage_output(
    output: &Path,
    project: &Path,
) -> io::Result<(PathBuf, PathBuf, tempfile::TempDir)> {
    let name = output
        .file_name()
        .ok_or_else(|| io::Error::other("Specify an output directory"))?;
    let parent = output
        .parent()
        .ok_or_else(|| io::Error::other("Specify an output directory"))?;
    fs::create_dir_all(parent)?;
    let parent = parent.canonicalize()?;
    let output = parent.join(name);
    if project.starts_with(&output) {
        return Err(io::Error::other(
            "Choose an output directory that does not contain the project root",
        ));
    }
    let stage = tempfile::tempdir_in(&parent)?;
    Ok((output, parent, stage))
}

fn identifier(name: &str) -> TaskResult {
    let mut bytes = name.bytes();
    if bytes
        .next()
        .is_some_and(|byte| byte.is_ascii_alphabetic() || byte == b'_')
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    {
        Ok(())
    } else {
        Err(TaskError::operation(format!("Invalid module name: {name}")))
    }
}
