//! Bind the isolated starter project to a verified Swift package.

mod application;
pub use application::{RustSwiftFramework, SwiftBinding, SwiftBuild};
use foundation_tasks::{TaskError, TaskResult};
use regex::{NoExpand, Regex};
use serde::Deserialize;
use std::{fs, path::Path};

#[derive(Deserialize)]
struct LocalPackage {
    swift_manifest: String,
    version: String,
    repositories: Repositories,
}

#[derive(Deserialize)]
struct Repositories {
    repository: String,
}

pub(super) fn local(record: &Path, package: &Path, project: &Path) -> TaskResult {
    let record: LocalPackage =
        serde_json::from_reader(fs::File::open(record).map_err(TaskError::operation)?)
            .map_err(TaskError::operation)?;
    point_candidate_project(
        project,
        &record.repositories.repository,
        &record.version,
        Some(package),
    )?;
    fs::write(package.join("Package.swift"), record.swift_manifest).map_err(TaskError::operation)
}

/// Set the package reference in an Xcode project.
///
/// # Errors
/// Returns file errors or a missing or ambiguous package reference.
pub fn point_project(
    project: &Path,
    repository: &str,
    version: &str,
    package: Option<&Path>,
) -> TaskResult {
    set_project_package(project, repository, version, package, false)
}

pub(super) fn point_candidate_project(
    project: &Path,
    repository: &str,
    version: &str,
    package: Option<&Path>,
) -> TaskResult {
    set_project_package(project, repository, version, package, true)
}

pub(super) async fn configure_xcode(
    ctx: &TaskContext,
    command: ProcessCommand,
    project: &Path,
) -> Result<ProcessCommand, TaskError> {
    let file = project.join("project.pbxproj");
    let contents = blocking::unblock(move || fs::read_to_string(file))
        .await
        .map_err(TaskError::operation)?;
    let legacy = Regex::new(
        r#"repositoryURL = "https://github\.com/ewe-studios/ewe_platform(?:\.git)?";\s*requirement = \{[^}]*kind = exactVersion;[^}]*version = "?0\.1\.2"?;[^}]*\};"#,
    )
    .map_err(TaskError::operation)?;
    if !legacy.is_match(&contents) {
        return Ok(command);
    }

    let env = ctx.require::<super::NativeBuildEnv>()?;
    let mut index = match &env.git_config_count {
        None => 0,
        Some(value) => value
            .to_str()
            .and_then(|value| value.parse::<usize>().ok())
            .ok_or_else(|| TaskError::operation("Invalid GIT_CONFIG_COUNT"))?,
    };
    // This release uses a binary framework. Its checkout needs only Swift package sources.
    let mut command = command.args(["-scmProvider", "system"]);
    for submodule in [
        "tools/dawn",
        "tools/emsdk",
        "tools/llama.cpp",
        "tools/whisper.cpp",
        ".agents",
    ] {
        command = command
            .env(
                format!("GIT_CONFIG_KEY_{index}"),
                format!("submodule.{submodule}.update"),
            )
            .env(format!("GIT_CONFIG_VALUE_{index}"), "none");
        index = index
            .checked_add(1)
            .ok_or_else(|| TaskError::operation("Invalid GIT_CONFIG_COUNT"))?;
    }
    Ok(command.env("GIT_CONFIG_COUNT", index.to_string()))
}

fn set_project_package(
    project: &Path,
    repository: &str,
    version: &str,
    package: Option<&Path>,
    candidate: bool,
) -> TaskResult {
    let url = format!("https://github.com/{repository}.git");
    let expected = if candidate {
        if version.is_empty()
            || !version
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b".+-".contains(&byte))
        {
            return Err(TaskError::operation(
                "The candidate has an invalid Swift version",
            ));
        }
        r"[0-9A-Za-z.+-]+".to_owned()
    } else {
        regex::escape(version)
    };
    let matcher = Regex::new(&format!(
        r#"repositoryURL = "{}";\s*requirement = \{{[^}}]*version = (?P<version>{expected});[^}}]*\}};"#,
        regex::escape(&url),
    ))
    .map_err(TaskError::operation)?;
    let mut text = fs::read_to_string(project).map_err(TaskError::operation)?;
    let mut references = matcher.captures_iter(&text);
    let found = references
        .next()
        .filter(|found| !candidate || found[0].contains("kind = exactVersion;"))
        .filter(|_| references.next().is_none())
        .ok_or_else(|| TaskError::operation("Expected one exact starter package reference"))?;
    if let Some(package) = package {
        let replacement = format!(
            "relativePath = {};",
            serde_json::to_string(package).map_err(TaskError::operation)?
        );
        let local = matcher.replace(&text, NoExpand(&replacement)).replace(
            "XCRemoteSwiftPackageReference",
            "XCLocalSwiftPackageReference",
        );
        fs::write(project, local).map_err(TaskError::operation)?;
    } else if candidate {
        let pinned = found
            .name("version")
            .ok_or_else(|| TaskError::operation("The starter package has no version"))?;
        text.replace_range(pinned.range(), version);
        fs::write(project, text).map_err(TaskError::operation)?;
    }
    Ok(())
}

use super::output::query;
use foundation_tasks::{ProcessCommand, TaskContext};

pub(super) async fn commit(
    ctx: &TaskContext,
    checkout: &Path,
    source: &str,
    manifest: &str,
) -> Result<String, TaskError> {
    let git = || ProcessCommand::new("git").current_dir(checkout);
    ctx.exec(git().args(["checkout", "--quiet", "--detach", source]))
        .await?;
    let path = checkout.join("Package.swift");
    let content = manifest.to_owned();
    let changed = blocking::unblock(move || -> std::io::Result<bool> {
        if fs::read_to_string(&path)? == content {
            return Ok(false);
        }
        fs::write(path, content)?;
        Ok(true)
    })
    .await
    .map_err(TaskError::operation)?;
    if !changed {
        return Ok(source.into());
    }
    ctx.exec(git().args(["-c", "core.autocrlf=false", "add", "--", "Package.swift"]))
        .await?;
    let time = query(ctx, git().args(["show", "-s", "--format=%ct", source])).await?;
    let date = format!(
        "{} +0000",
        std::str::from_utf8(&time)
            .map_err(TaskError::operation)?
            .trim()
    );
    let mut create = git();
    for person in ["AUTHOR", "COMMITTER"] {
        create = create
            .env(format!("GIT_{person}_NAME"), "Native UI Release")
            .env(
                format!("GIT_{person}_EMAIL"),
                "native-ui-release@users.noreply.github.com",
            )
            .env(format!("GIT_{person}_DATE"), &date);
    }
    ctx.exec(create.args([
        "-c",
        "commit.gpgsign=false",
        "-c",
        "core.hooksPath=/dev/null",
        "commit",
        "--quiet",
        "-m",
        "Set the native library checksum for this release",
    ]))
    .await?;
    let head = query(ctx, git().args(["rev-parse", "HEAD"])).await?;
    Ok(std::str::from_utf8(&head)
        .map_err(TaskError::operation)?
        .trim()
        .into())
}

/// Return the reproducible release revision and the Swift package manifest.
///
/// Read manifest bytes from the Git revision. Keep the source checkout clean.
/// A changed checksum creates a commit in a temporary clone.
///
/// # Errors
/// Returns an error if the manifest has no unique archive URL or Git cannot reproduce the revision.
pub async fn release(
    ctx: &TaskContext,
    root: &Path,
    source: &str,
    url: &str,
    checksum: &str,
) -> Result<(String, String), TaskError> {
    let original = query(
        ctx,
        ProcessCommand::new("git")
            .current_dir(root)
            .args(["cat-file", "blob"])
            .arg(format!("{source}:Package.swift")),
    )
    .await?;
    let original = String::from_utf8(original).map_err(TaskError::operation)?;
    let mut pattern = archive_link(url)?;
    if !pattern.is_match(&original)
        && root.join("release/native-ui.toml").is_file()
        && super::stage::candidate_config(root)?.apple_url() == url
    {
        pattern = archive_link(&super::stage::config(root)?.apple_url())?;
    }
    if pattern.find_iter(&original).count() != 1 {
        return Err(TaskError::operation(
            "Expected one checksum for the release URL",
        ));
    }
    let manifest = pattern
        .replace(&original, |m: &regex::Captures<'_>| {
            format!("{}{url}{}{checksum}{}", &m[1], &m[2], &m[3])
        })
        .into_owned();
    if manifest == original {
        return Ok((source.into(), manifest));
    }
    let stage = blocking::unblock(tempfile::tempdir)
        .await
        .map_err(TaskError::operation)?;
    ctx.exec(
        ProcessCommand::new("git")
            .current_dir(root)
            .args(["clone", "--quiet", "--no-checkout"])
            .arg(root)
            .arg(stage.path()),
    )
    .await?;
    let revision = commit(ctx, stage.path(), source, &manifest).await?;
    Ok((revision, manifest))
}

fn archive_link(url: &str) -> Result<Regex, TaskError> {
    Regex::new(&format!(
        r#"(url:\s*"){}(",\s*checksum:\s*")[a-f0-9]{{64}}(")"#,
        regex::escape(url)
    ))
    .map_err(TaskError::operation)
}
