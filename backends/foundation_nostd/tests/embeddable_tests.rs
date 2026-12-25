extern crate alloc;

use alloc::vec::Vec;
use foundation_nostd::embeddable::{
    DataCompression, DirectoryData, EmbeddableDirectory, EmbeddedDirectory, FileInfo,
    HasCompression, StaticDirectoryData,
};

struct SampleAssets;

impl HasCompression for SampleAssets {
    fn compression(&self) -> DataCompression {
        DataCompression::NONE
    }
}

impl DirectoryData for SampleAssets {
    const FILES_DATA: &'static [StaticDirectoryData] = &[
        (0, "", "", &[], None),
        (1, "root.txt", "sample/root.txt", b"root-bytes", None),
        (2, "icons", "sample/icons", &[], None),
        (
            3,
            "icons/check.svg",
            "sample/icons/check.svg",
            b"<svg>check</svg>",
            None,
        ),
        (
            4,
            "icons/actions/save.svg",
            "sample/icons/actions/save.svg",
            b"<svg>save</svg>",
            None,
        ),
        (
            5,
            "icons-extra/other.svg",
            "sample/icons-extra/other.svg",
            b"<svg>other</svg>",
            None,
        ),
        (
            6,
            "images/logo.png",
            "sample/images/logo.png",
            b"png-bytes",
            None,
        ),
    ];
}

impl EmbeddableDirectory for SampleAssets {
    const FILES_METADATA: &'static [FileInfo] = &[
        FileInfo::create(Some(0), "", "sample", "", "", "", "", "", None, None, true),
        FileInfo::create(
            Some(1),
            "",
            "root.txt",
            "root.txt",
            "sample/root.txt",
            "",
            "h1",
            "\"h1\"",
            Some("text/plain"),
            None,
            false,
        ),
        FileInfo::create(
            Some(2),
            "",
            "icons",
            "icons",
            "sample/icons",
            "",
            "",
            "",
            None,
            None,
            true,
        ),
        FileInfo::create(
            Some(3),
            "",
            "check.svg",
            "icons/check.svg",
            "sample/icons/check.svg",
            "",
            "h3",
            "\"h3\"",
            Some("image/svg+xml"),
            None,
            false,
        ),
        FileInfo::create(
            Some(4),
            "",
            "save.svg",
            "icons/actions/save.svg",
            "sample/icons/actions/save.svg",
            "",
            "h4",
            "\"h4\"",
            Some("image/svg+xml"),
            None,
            false,
        ),
        FileInfo::create(
            Some(5),
            "",
            "other.svg",
            "icons-extra/other.svg",
            "sample/icons-extra/other.svg",
            "",
            "h5",
            "\"h5\"",
            Some("image/svg+xml"),
            None,
            false,
        ),
        FileInfo::create(
            Some(6),
            "",
            "logo.png",
            "images/logo.png",
            "sample/images/logo.png",
            "",
            "h6",
            "\"h6\"",
            Some("image/png"),
            None,
            false,
        ),
    ];
}

struct EmptyAssets;

impl HasCompression for EmptyAssets {
    fn compression(&self) -> DataCompression {
        DataCompression::NONE
    }
}

impl DirectoryData for EmptyAssets {
    const FILES_DATA: &'static [StaticDirectoryData] = &[];
}

impl EmbeddableDirectory for EmptyAssets {
    const FILES_METADATA: &'static [FileInfo] = &[];
}

const SAMPLE_DIR: EmbeddedDirectory = EmbeddedDirectory::from_embedded::<SampleAssets>();
const ICONS_DIR: EmbeddedDirectory = SAMPLE_DIR.scoped("icons/");
const ACTIONS_DIR: EmbeddedDirectory = ICONS_DIR.scoped("/actions/");

#[test]
fn root_embedded_directory_exposes_all_files_and_rejects_traversal() {
    assert_eq!(SAMPLE_DIR.len(), 5);
    assert!(!SAMPLE_DIR.is_empty());

    assert_eq!(SAMPLE_DIR.get("root.txt"), Some(b"root-bytes".as_slice()));
    assert_eq!(SAMPLE_DIR.get("/root.txt"), Some(b"root-bytes".as_slice()));
    assert_eq!(
        SAMPLE_DIR.get("sample/root.txt"),
        Some(b"root-bytes".as_slice())
    );
    assert_eq!(
        SAMPLE_DIR.get("icons/check.svg"),
        Some(b"<svg>check</svg>".as_slice())
    );

    assert!(SAMPLE_DIR.contains("images/logo.png"));
    assert_eq!(
        SAMPLE_DIR
            .info("images/logo.png")
            .and_then(|info| info.mime_type),
        Some("image/png")
    );

    assert_eq!(SAMPLE_DIR.get(""), None);
    assert_eq!(SAMPLE_DIR.get("/"), None);
    assert_eq!(SAMPLE_DIR.get("icons"), None);
    assert_eq!(SAMPLE_DIR.get("../root.txt"), None);
    assert_eq!(SAMPLE_DIR.get("icons/../root.txt"), None);
    assert_eq!(SAMPLE_DIR.get("icons\\check.svg"), None);
    assert!(!SAMPLE_DIR.contains("missing.txt"));
}

#[test]
fn scoped_directory_isolates_subdirectory_and_strips_prefix() {
    assert_eq!(ICONS_DIR.len(), 2);
    assert!(!ICONS_DIR.is_empty());

    let listed: Vec<&str> = ICONS_DIR.list().collect();
    assert_eq!(listed, ["check.svg", "actions/save.svg"]);

    let entries: Vec<(&str, &[u8])> = ICONS_DIR.entries().collect();
    assert_eq!(
        entries,
        [
            ("check.svg", b"<svg>check</svg>".as_slice()),
            ("actions/save.svg", b"<svg>save</svg>".as_slice()),
        ]
    );

    assert_eq!(
        ICONS_DIR.get("check.svg"),
        Some(b"<svg>check</svg>".as_slice())
    );
    assert_eq!(
        ICONS_DIR.get("/actions/save.svg"),
        Some(b"<svg>save</svg>".as_slice())
    );
    assert!(ICONS_DIR.contains("check.svg"));
    assert_eq!(
        ICONS_DIR.info("check.svg").map(|info| info.source_name),
        Some("check.svg")
    );

    // Sibling files outside scope and prefix-similar directories are hidden.
    assert_eq!(ICONS_DIR.get("root.txt"), None);
    assert_eq!(ICONS_DIR.get("images/logo.png"), None);
    assert_eq!(ICONS_DIR.get("icons-extra/other.svg"), None);
    assert_eq!(ICONS_DIR.get("other.svg"), None);
    assert_eq!(ICONS_DIR.get("icons/check.svg"), None);
    assert_eq!(ICONS_DIR.get("../root.txt"), None);
    assert_eq!(ICONS_DIR.get("../images/logo.png"), None);
}

#[test]
fn nested_and_multi_segment_scoping_match_identically() {
    let direct = SAMPLE_DIR.scoped("icons/actions");
    assert_eq!(ACTIONS_DIR.len(), 1);
    assert_eq!(direct.len(), 1);

    assert_eq!(
        ACTIONS_DIR.get("save.svg"),
        Some(b"<svg>save</svg>".as_slice())
    );
    assert_eq!(direct.get("save.svg"), Some(b"<svg>save</svg>".as_slice()));
    assert_eq!(ACTIONS_DIR.get("check.svg"), None);
    assert_eq!(ACTIONS_DIR.get("../check.svg"), None);

    let listed: Vec<&str> = ACTIONS_DIR.list().collect();
    assert_eq!(listed, ["save.svg"]);
}

#[test]
fn empty_and_invalid_scopes_yield_no_files() {
    let empty_dir = EmbeddedDirectory::from_embedded::<EmptyAssets>();
    assert!(empty_dir.is_empty());
    assert_eq!(empty_dir.len(), 0);
    assert_eq!(empty_dir.list().count(), 0);
    assert_eq!(empty_dir.entries().count(), 0);

    let missing_scope = SAMPLE_DIR.scoped("does-not-exist");
    assert!(missing_scope.is_empty());
    assert_eq!(missing_scope.len(), 0);
    assert_eq!(missing_scope.get("check.svg"), None);

    let traversal_scope = SAMPLE_DIR.scoped("..");
    assert!(traversal_scope.is_empty());
    assert_eq!(traversal_scope.get("root.txt"), None);

    let escaped_scope = ICONS_DIR.scoped("../images");
    assert!(escaped_scope.is_empty());
    assert_eq!(escaped_scope.get("logo.png"), None);

    let noop_scope = SAMPLE_DIR.scoped("/");
    assert_eq!(noop_scope.len(), SAMPLE_DIR.len());
}
