extern crate alloc;

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use foundation_nostd::path::{PurePath, PurePathBuf};

#[test]
fn pure_path_basics_and_conversions() {
    let p = PurePath::new("assets/icons/check.svg");
    assert_eq!(p.as_str(), "assets/icons/check.svg");
    assert!(!p.is_empty());
    assert!(p.is_relative());
    assert!(!p.is_absolute());

    let abs = PurePath::new("/assets/icons/check.svg");
    assert!(abs.is_absolute());
    assert!(!abs.is_relative());

    let win_abs = PurePath::new("\\assets\\icons\\check.svg");
    assert!(win_abs.is_absolute());

    let empty = PurePath::new("");
    assert!(empty.is_empty());
    assert!(empty.is_relative());

    let buf_from_str = PurePathBuf::from("a/b");
    let buf_from_string = PurePathBuf::from(String::from("a/b"));
    let buf_from_ref = PurePathBuf::from(PurePath::new("a/b"));
    assert_eq!(buf_from_str, buf_from_string);
    assert_eq!(buf_from_str, buf_from_ref);
    assert_eq!(buf_from_str.as_str(), "a/b");
    assert_eq!(format!("{buf_from_str}"), "a/b");

    let as_str: &str = buf_from_str.as_ref();
    let as_pure: &PurePath = buf_from_str.as_ref();
    assert_eq!(as_str, "a/b");
    assert_eq!(as_pure, PurePath::new("a/b"));
    let raw: String = buf_from_str.into();
    assert_eq!(raw, "a/b");
}

#[test]
fn pure_path_components_and_equality() {
    let a: Vec<&str> = PurePath::new("a//b/./c/").components().collect();
    assert_eq!(a, ["a", "b", "c"]);

    let b: Vec<&str> = PurePath::new("a\\b\\c").components().collect();
    assert_eq!(b, ["a", "b", "c"]);

    let abs: Vec<&str> = PurePath::new("/a//b/c/").components().collect();
    assert_eq!(abs, ["/", "a", "b", "c"]);

    let rev: Vec<&str> = PurePath::new("/a/b/c").components().rev().collect();
    assert_eq!(rev, ["c", "b", "a", "/"]);

    assert_eq!(PurePath::new("a//b/./c"), PurePath::new("a/b/c"));
    assert_ne!(PurePath::new("/a/b"), PurePath::new("a/b"));

    let mut set = BTreeSet::new();
    set.insert(PurePathBuf::from("b/c"));
    set.insert(PurePathBuf::from("a//b"));
    set.insert(PurePathBuf::from("a/./b"));
    assert_eq!(set.len(), 2);
}

#[test]
fn pure_path_file_parts_and_parent() {
    let p = PurePath::new("dir/archive.tar.gz");
    assert_eq!(p.file_name(), Some("archive.tar.gz"));
    assert_eq!(p.file_stem(), Some("archive.tar"));
    assert_eq!(p.extension(), Some("gz"));
    assert_eq!(p.parent(), Some(PurePath::new("dir")));

    let dotfile = PurePath::new("/etc/.gitignore");
    assert_eq!(dotfile.file_name(), Some(".gitignore"));
    assert_eq!(dotfile.file_stem(), Some(".gitignore"));
    assert_eq!(dotfile.extension(), None);
    assert_eq!(dotfile.parent(), Some(PurePath::new("/etc")));

    let root_file = PurePath::new("/hello.txt");
    assert_eq!(root_file.file_name(), Some("hello.txt"));
    assert_eq!(root_file.parent(), Some(PurePath::new("/")));

    let single = PurePath::new("hello.txt");
    assert_eq!(single.file_name(), Some("hello.txt"));
    assert_eq!(single.parent(), Some(PurePath::new("")));

    assert_eq!(PurePath::new("/").file_name(), None);
    assert_eq!(PurePath::new("/").parent(), None);
    assert_eq!(PurePath::new("").file_name(), None);
    assert_eq!(PurePath::new("").parent(), None);
    assert_eq!(PurePath::new("a/..").file_name(), None);
    assert_eq!(PurePath::new("a/b/.").file_name(), Some("b"));
    assert_eq!(PurePath::new("a/b/.").parent(), Some(PurePath::new("a")));
}

#[test]
fn pure_path_prefix_and_traversal() {
    let p = PurePath::new("icons/actions/save.svg");
    assert!(p.starts_with(PurePath::new("icons")));
    assert!(p.starts_with(PurePath::new("icons/actions")));
    assert!(!p.starts_with(PurePath::new("icon")));
    assert!(!p.starts_with(PurePath::new("/icons")));

    assert_eq!(
        p.strip_prefix(PurePath::new("icons")).map(PurePath::as_str),
        Some("actions/save.svg")
    );
    assert_eq!(
        p.strip_prefix(PurePath::new("icons/actions/"))
            .map(PurePath::as_str),
        Some("save.svg")
    );
    assert_eq!(p.strip_prefix(PurePath::new("icon")), None);
    assert_eq!(p.strip_prefix(PurePath::new("/icons")), None);

    let abs = PurePath::new("/icons/save.svg");
    assert_eq!(
        abs.strip_prefix(PurePath::new("/")).map(PurePath::as_str),
        Some("icons/save.svg")
    );
    assert_eq!(
        abs.strip_prefix(PurePath::new("/icons"))
            .map(PurePath::as_str),
        Some("save.svg")
    );

    assert!(PurePath::new("..").has_parent_traversal());
    assert!(PurePath::new("a/../b").has_parent_traversal());
    assert!(PurePath::new("a\\..\\b").has_parent_traversal());
    assert!(PurePath::new("/../etc/passwd").has_parent_traversal());
    assert!(!PurePath::new("a..b.png").has_parent_traversal());
    assert!(!PurePath::new("a/./b").has_parent_traversal());
}

#[test]
fn pure_path_join_normalize_and_mutations() {
    assert_eq!(
        PurePath::new("a/b").join("c/d").as_str(),
        "a/b/c/d"
    );
    assert_eq!(
        PurePath::new("a/b/").join("c/d").as_str(),
        "a/b/c/d"
    );
    assert_eq!(
        PurePath::new("a/b").join("/abs/path").as_str(),
        "/abs/path"
    );
    assert_eq!(PurePath::new("").join("c").as_str(), "c");
    assert_eq!(PurePath::new("a").join("").as_str(), "a");

    let mut owned = PurePathBuf::from("icons");
    owned.push("check.svg");
    assert_eq!(owned.as_str(), "icons/check.svg");

    assert_eq!(PurePath::new("a//b/./c/../d").normalize().as_str(), "a/b/d");
    assert_eq!(PurePath::new("/../../a/b/..").normalize().as_str(), "/a");
    assert_eq!(PurePath::new("../a/../b").normalize().as_str(), "../b");
    assert_eq!(PurePath::new("a\\b\\..\\c").normalize().as_str(), "a/c");
    assert_eq!(PurePath::new("/").normalize().as_str(), "/");

    assert_eq!(
        PurePath::new("a/b.txt").with_extension("md").as_str(),
        "a/b.md"
    );
    assert_eq!(
        PurePath::new("a/b.txt").with_extension(".png").as_str(),
        "a/b.png"
    );
    assert_eq!(
        PurePath::new("a/b.txt").with_extension("").as_str(),
        "a/b"
    );
    assert_eq!(
        PurePath::new("a/.hidden").with_extension("txt").as_str(),
        "a/.hidden.txt"
    );
    assert_eq!(
        PurePath::new("a/old.txt").with_file_name("new.svg").as_str(),
        "a/new.svg"
    );
    assert_eq!(
        PurePath::new("/").with_file_name("root.txt").as_str(),
        "/root.txt"
    );
}
