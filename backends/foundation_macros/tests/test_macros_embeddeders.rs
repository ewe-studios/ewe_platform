use foundation_macros::{EmbedDirectoryAs, EmbedFileAs, MobileDirectory};
use foundation_nostd::embeddable::{DirectoryData, FileData};
use foundation_nostd::mobile::MobileDirectory as _;
use std::path::PathBuf;

#[derive(EmbedFileAs, Default)]
#[source = "$CURRENT_CRATE/hello/world.js"]
#[with_utf16]
pub struct JSHostRuntime;

#[derive(EmbedFileAs, Default)]
#[source = "$CURRENT_CRATE/tests/fixtures/binary-data.bin"]
pub struct BinaryAsset;

#[derive(EmbedDirectoryAs, Default)]
#[source = "$CURRENT_CRATE/hello"]
#[with_utf16]
pub struct JSHostRuntimeAssets;

#[test]
fn can_read_data_from_js_host_runtime() {
    let runtime = JSHostRuntime;
    assert_eq!(runtime.read_utf8(), Some(b"world;\n".to_vec()));
    assert_eq!(
        JSHostRuntimeAssets.read_utf8_for("world.js"),
        runtime.read_utf8()
    );
    assert_eq!(BinaryAsset.read_utf8(), Some(vec![0, 255, 127, 128]));
    let utf16 = runtime.read_utf16().expect("UTF-16 data");
    assert_eq!(JSHostRuntimeAssets.read_utf16_for("world.js"), Some(utf16));
}

#[derive(MobileDirectory)]
#[source = "$CARGO_MANIFEST_DIR/hello"]
struct MobileAssets {
    root: PathBuf,
}

#[test]
fn mobile_assets_keep_metadata_and_use_the_runtime_root() {
    let directory = tempfile::tempdir().expect("asset root");
    let assets = MobileAssets {
        root: directory.path().to_path_buf(),
    };
    let metadata = assets.info_for("world.js").expect("embedded file metadata");
    assert_eq!(metadata.source_name, "world.js");
    assert_eq!(assets.root(), directory.path());
}

#[derive(EmbedFileAs, Default)]
#[source = "$ROOT_CRATE/backends/foundation_macros/hello/world.js"]
struct WorkspaceFile;

#[derive(EmbedDirectoryAs, Default)]
#[source = "$ROOT_CRATE/backends/foundation_macros/hello"]
struct WorkspaceDirectory;

#[derive(EmbedFileAs, Default)]
#[source = "$CRATE/hello/world.js"]
struct CrateAliasFile;

#[derive(EmbedDirectoryAs, Default)]
#[source = "hello"]
struct RelativeDirectory;

#[test]
fn workspace_paths_cross_directories_without_manifests() {
    let expected = Some(b"world;\n".to_vec());
    assert_eq!(WorkspaceFile.read_utf8(), expected);
    assert_eq!(WorkspaceDirectory.read_utf8_for("world.js"), expected);
    assert_eq!(CrateAliasFile.read_utf8(), expected);
    assert_eq!(RelativeDirectory.read_utf8_for("world.js"), expected);
}

#[test]
fn workspace_paths_respect_explicit_membership_and_standalone_packages() {
    use std::{env, fs, path::Path, process::Command};

    let fixture = tempfile::Builder::new()
        .prefix("asset workspace ")
        .tempdir()
        .expect("temporary asset workspace");
    let root = fixture.path();
    let macro_crate = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo = macro_crate.join("../..");
    let path = |path: &Path| serde_json::to_string(path).expect("encode Cargo dependency path");
    fs::write(
        root.join("Cargo.toml"),
        r#"[workspace]
members = ["between/group/member"]
exclude = ["between/group/standalone"]
resolver = "2"

[profile.uat]
inherits = "dev"
"#,
    )
    .expect("workspace manifest");
    fs::create_dir(root.join("assets")).expect("workspace assets");
    fs::write(root.join("assets/value.txt"), "asset-member").expect("workspace asset");
    fs::copy(repo.join("Cargo.lock"), root.join("Cargo.lock")).expect("workspace dependency lock");

    let between = root.join("between");
    fs::create_dir(&between).expect("intermediate workspace");
    fs::write(
        between.join("Cargo.toml"),
        "[workspace]\nexclude = [\"group/member\", \"group/standalone\"]\nresolver = \"2\"\n",
    )
    .expect("intermediate manifest");

    for (name, workspace) in [("member", "workspace = \"../../..\""), ("standalone", "")] {
        let package = between.join("group").join(name);
        fs::create_dir_all(package.join("src")).expect("fixture source directory");
        let crate_name = format!("asset-{name}");
        let mut manifest = format!(
            "[package]\nname = \"{crate_name}\"\nversion = \"0.0.0\"\nedition = \"2021\"\n{workspace}\n\
             [dependencies]\nfoundation_macros = {{ path = {} }}\n\
             foundation_nostd = {{ path = {} }}\n",
            path(macro_crate),
            path(&macro_crate.join("../foundation_nostd")),
        );
        if name == "standalone" {
            manifest.push_str("\n[profile.uat]\ninherits = \"dev\"\n");
            fs::create_dir(package.join("assets")).expect("standalone assets");
            fs::write(package.join("assets/value.txt"), crate_name).expect("standalone asset");
            fs::copy(repo.join("Cargo.lock"), package.join("Cargo.lock"))
                .expect("standalone dependency lock");
        }
        fs::write(package.join("Cargo.toml"), manifest).expect("fixture manifest");
        fs::write(
            package.join("src/main.rs"),
            include_str!("fixtures/workspace-assets.rs"),
        )
        .expect("fixture main");

        let target = env::var_os("CARGO_TARGET_DIR")
            .map_or_else(|| repo.join("target"), |target| repo.join(target));
        let status = Command::new(env!("CARGO"))
            .current_dir(&package)
            .args(["run", "--offline", "--profile", "uat", "--target-dir"])
            .arg(target)
            .status()
            .expect("run asset fixture");
        assert!(status.success(), "{name} asset fixture failed: {status}");
    }
}
