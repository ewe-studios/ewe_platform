//! Check browser packaging settings before compiling a browser module.

#![cfg(all(feature = "browser-package", not(target_family = "wasm")))]

use std::fs;

use foundation_resources::package::prepare_browser;

const BINDINGS: &str = r#"
module_path = "gallery.wasm"

[bindings]
output = "bindings.js"
"#;

#[test]
fn rejects_escaping_and_overlapping_output_paths() {
    let directory = tempfile::tempdir().unwrap();
    let manifest = directory.path().join("Cargo.toml");
    let settings = manifest.with_file_name("browser.toml");

    for (configuration, expected) in [
        (
            BINDINGS.replace("bindings.js", "../bindings.js"),
            "resource",
        ),
        (
            format!(
                "{BINDINGS}\n[[workspace_companion]]\npackage='worker'\noutput_name='worker'\ndestination='../worker'"
            ),
            "resource",
        ),
        (
            format!(
                "{BINDINGS}\n[[workspace_companion]]\npackage='worker'\noutput_name='BINDINGS'\ndestination='.'"
            ),
            "Duplicate browser output",
        ),
        (
            format!(
                "{BINDINGS}\n[[workspace_companion]]\npackage='worker'\noutput_name='worker'\ndestination='bindings.js'"
            ),
            "Overlapping browser output",
        ),
        (
            format!("entry = 'app.js'\n{BINDINGS}"),
            "Choose an entry or a bindings output",
        ),
    ] {
        fs::write(&settings, configuration).unwrap();
        let error = prepare_browser(&manifest, false, true).unwrap_err();
        assert!(
            error
                .to_string()
                .to_lowercase()
                .contains(&expected.to_lowercase()),
            "{error}"
        );
    }
}

#[test]
fn rejects_missing_workspace_package_before_compilation() {
    let directory = tempfile::tempdir().unwrap();
    let manifest = directory.path().join("Cargo.toml");
    fs::create_dir(directory.path().join("src")).unwrap();
    fs::write(directory.path().join("src/lib.rs"), "").unwrap();
    fs::write(
        &manifest,
        "[workspace]\n[package]\nname='browser-fixture'\nversion='0.1.0'\nedition='2024'\n",
    )
    .unwrap();
    fs::write(
        manifest.with_file_name("browser.toml"),
        format!(
            "{BINDINGS}\n[[workspace_companion]]\npackage='missing-worker'\noutput_name='worker'\ndestination='.'"
        ),
    )
    .unwrap();

    let error = prepare_browser(&manifest, false, true).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("Missing browser workspace package missing-worker"),
        "{error}"
    );
}
