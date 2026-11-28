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
