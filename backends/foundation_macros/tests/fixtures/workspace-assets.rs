use foundation_macros::{EmbedDirectoryAs, EmbedFileAs};
use foundation_nostd::embeddable::{DirectoryData, FileData};

#[derive(EmbedFileAs, Default)]
#[source = "$ROOT_CRATE/assets/value.txt"]
struct Asset;

#[derive(EmbedDirectoryAs, Default)]
#[source = "$ROOT_CRATE/assets"]
struct Assets;

fn main() {
    let expected = Some(env!("CARGO_PKG_NAME").as_bytes().to_vec());
    assert_eq!(Asset.read_utf8(), expected);
    assert_eq!(Assets.read_utf8_for("value.txt"), expected);
}
