//! Create the source of a deploy task while preserving project files.

use std::fmt::Write as _;
use std::io::ErrorKind;
use std::path::Path;

use foundation_nativeapis::shared::vfs::{error::VfsError, AsyncVfsFile, AsyncVfsFileSystem};

use super::{files::ensure_dir, validate_name, RegistryError};

/// Files created or found during project setup.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ProjectTemplateReport {
    /// Source and settings files created by this setup.
    pub created: Vec<String>,
    /// Files that already contain the project's own work.
    pub existing: Vec<String>,
}

/// Create a project-owned deployment task through the supplied project filesystem.
///
/// An optional workspace root selects local platform sources. The default
/// uses the platform repository. A second setup preserves the project files.
///
/// # Errors
/// Returns invalid project input or a filesystem error.
pub async fn setup_project<F: AsyncVfsFileSystem>(
    files: &F,
    project: &str,
    platform_root: Option<&Path>,
) -> Result<ProjectTemplateReport, RegistryError> {
    validate_name(project, "project")?;
    for directory in [
        "/src",
        "/src/tasks",
        "/deploy",
        "/deploy/cf",
        "/deploy/cf/sandboxes",
    ] {
        ensure_dir(files, directory).await?;
    }

    let manifest = cargo_manifest(project, platform_root);
    let task_source = include_str!("template/deploy.rs.txt").replace("__PROJECT_NAME__", project);
    let paths = [
        ("Cargo.toml", manifest.as_str()),
        ("src/main.rs", include_str!("template/main.rs.txt")),
        ("src/tasks/deploy.rs", task_source.as_str()),
        ("deploy/cf/sandboxes/.gitignore", ".locks/\n*.tmp\n"),
    ];
    let mut report = ProjectTemplateReport::default();
    for (path, body) in paths {
        if create_file(files, path, body).await? {
            report.created.push(path.into());
        } else {
            report.existing.push(path.into());
        }
    }
    Ok(report)
}

fn cargo_manifest(project: &str, platform_root: Option<&Path>) -> String {
    let mut manifest = format!(
        "[package]\nname = {project:?}\nversion = \"0.1.0\"\nedition = \"2021\"\npublish = false\n\n[workspace]\n\n[dependencies.foundation_sandbox]\n"
    );
    if let Some(platform) = platform_root {
        let root = platform.join("backends/foundation_sandbox");
        let path = toml::Value::String(root.to_string_lossy().into_owned());
        writeln!(manifest, "path = {path}").expect("writing to a string cannot fail");
    } else {
        manifest.push_str("git = \"https://github.com/ewe-studios/ewe_platform.git\"\n");
    }
    manifest.push_str("default-features = false\nfeatures = [\"deployment-project-task\"]\n");
    manifest
}

async fn create_file<F: AsyncVfsFileSystem>(
    files: &F,
    path: &str,
    body: &str,
) -> Result<bool, RegistryError> {
    let location = format!("/{path}");
    let file = match files.create_async(location.clone(), 0o644).await {
        Ok(file) => file,
        Err(error) => match error.current_context() {
            VfsError::AlreadyExists { .. } => return Ok(false),
            VfsError::Io { source } if source.kind() == ErrorKind::AlreadyExists => {
                return Ok(false);
            }
            _ => return Err(RegistryError::Storage),
        },
    };
    let stored = match file.write_at_async(body.as_bytes().to_vec(), 0).await {
        Ok(written) if written == body.len() => file.sync_data_async().await.is_ok(),
        _ => false,
    };
    drop(file);
    if !stored {
        files
            .remove_async(location)
            .await
            .map_err(|_| RegistryError::Storage)?;
        return Err(RegistryError::Storage);
    }
    Ok(true)
}
