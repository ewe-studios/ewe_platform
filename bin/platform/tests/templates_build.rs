//! Every project template generates a project that compiles.
//!
//! Check generated manifests and optionally build against a Cargo registry fixture.

use std::path::Path;
use std::process::Command;

use foundation_packager::{Directorate, PackageConfig, PackageGenerator};
use foundation_ui_project::{ProjectTemplates, RUST_CRATE_VERSIONS};

/// `(template name, generated directory name)`.
const TEMPLATES: &[(&str, &str)] = &[
    ("api-app", "http_app"),
    ("static-html-app", "static_html_app"),
    ("web-app", "web_app"),
];

#[test]
fn templates_generate_projects_that_build() {
    let work = std::env::temp_dir().join("ewe-templates-build");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).expect("create work dir");

    // One shared target dir so shared dependencies compile once across templates.
    let target_dir = std::env::var_os("CARGO_TARGET_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| work.join("target"));
    let projects_dir = work.join("projects");
    std::fs::create_dir_all(&projects_dir).expect("create projects dir");

    let versions: toml::Table = RUST_CRATE_VERSIONS.parse().unwrap();
    for (template_name, package_name) in TEMPLATES {
        let mut params = serde_json::Map::new();
        params.insert(
            "RUST_CRATES".into(),
            serde_json::to_value(&versions).unwrap(),
        );
        params.insert(
            "GITHUB_NAMESPACE".into(),
            "https://github.com/ewe-studios/ewe_platform".into(),
        );
        params.insert("PROJECT_NAME".into(), (*package_name).into());
        params.insert("TEMPLATE_NAME".into(), (*template_name).into());
        params.insert(
            "ROOT_PROJECT_DIRECTORY".into(),
            projects_dir.to_string_lossy().to_string().into(),
        );
        params.insert(
            "PROJECT_DIRECTORY".into(),
            projects_dir
                .join(package_name)
                .to_string_lossy()
                .to_string()
                .into(),
        );

        let config =
            PackageConfig::new(projects_dir.clone(), params, *template_name, *package_name);
        let generator = PackageGenerator::new(Directorate::<ProjectTemplates>::default());
        generator.create(config).expect("generate project");

        let generated_dir = projects_dir.join(package_name);

        // The templates that serve HTML must write responses through the async
        // writer: the synchronous `respond_to_buffer::*` helpers truncate on a
        // non-blocking socket. The API-only template has no handler of its own.
        let source = project_sources(&generated_dir);
        if matches!(*template_name, "web-app" | "static-html-app") {
            assert!(
                source.contains("StaticFileHandler::from_resources(PackagedResources)"),
                "template {template_name} must use the streamed resource handler"
            );
            let page = std::fs::read_to_string(generated_dir.join("public/index.html")).unwrap();
            assert!(page.contains(&format!("<title>{package_name}</title>")));
        }
        assert!(
            !source.contains("respond::") && !source.contains("respond_to_buffer::"),
            "template {template_name} still uses the synchronous buffer helper"
        );

        let cargo_manifest = generated_dir.join("Cargo.toml");
        let manifest = std::fs::read_to_string(&cargo_manifest).expect("read generated Cargo.toml");
        assert_registry_dependencies(&manifest, &versions);
        let Some(registry_config) = std::env::var_os("EWE_TEST_REGISTRY_CONFIG") else {
            continue;
        };
        let output = Command::new("cargo")
            .arg("--config")
            .arg(registry_config)
            .args(["check", "--profile", "uat", "--message-format=json"])
            .env("CARGO_PROFILE_UAT_INHERITS", "dev")
            .env("CARGO_TARGET_DIR", &target_dir)
            .current_dir(&generated_dir)
            .output()
            .expect("run cargo check");

        let errors = rendered_errors(&String::from_utf8_lossy(&output.stdout));
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            output.status.success(),
            "cargo check failed for template {template_name}:\n{errors}\n{stderr}"
        );

        // A generated project must build with no warning of its own. Warnings
        // from registry dependencies do not belong to the template.
        let warnings = project_warnings(&output.stdout, &generated_dir);
        assert!(
            warnings.is_empty(),
            "template {template_name} builds with warnings:\n{}",
            warnings.join("\n")
        );
    }
}

fn assert_registry_dependencies(manifest: &str, versions: &toml::Table) {
    let manifest: toml::Table = manifest.parse().unwrap();
    assert!(!manifest.contains_key("patch"));
    for table in ["dependencies", "build-dependencies"] {
        if let Some(dependencies) = manifest.get(table).and_then(toml::Value::as_table) {
            for (name, settings) in dependencies {
                if name.starts_with("foundation_") {
                    let version = versions[name].as_str().unwrap();
                    assert_eq!(
                        settings["version"].as_str(),
                        Some(format!("={version}").as_str())
                    );
                    assert!(settings.get("git").is_none());
                    assert!(settings.get("path").is_none());
                }
            }
        }
    }
}

/// Every `.rs` file under the generated project's `src/`, joined.
fn project_sources(root: &Path) -> String {
    let mut out = String::new();
    let mut stack = vec![root.join("src")];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                out.push_str(&std::fs::read_to_string(&path).unwrap_or_default());
                out.push('\n');
            }
        }
    }
    out
}

/// Warnings from `cargo check --message-format=json` whose source lies inside
/// the generated project.
fn project_warnings(stdout: &[u8], root: &Path) -> Vec<String> {
    let root = root.to_string_lossy();
    String::from_utf8_lossy(stdout)
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|value| value["reason"] == "compiler-message")
        .filter(|value| value["message"]["level"] == "warning")
        .filter(|value| {
            value["target"]["src_path"]
                .as_str()
                .is_some_and(|src| src.starts_with(root.as_ref()))
        })
        .map(|value| {
            value["message"]["rendered"]
                .as_str()
                .unwrap_or_default()
                .to_string()
        })
        .collect()
}

/// The rendered text of each compiler error in `cargo --message-format=json`
/// output. The errors are on stdout, one JSON object per line, so without
/// this a failure shows only "could not compile".
fn rendered_errors(stdout: &str) -> String {
    stdout
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|msg| msg["message"]["level"] == "error")
        .filter_map(|msg| msg["message"]["rendered"].as_str().map(str::to_owned))
        .collect()
}
