//! WHY: The embedded handle and the named constants must return the same bytes.
//! A host chooses one form, and both forms feed the same runtime interface.
//!
//! WHAT: Compare `Embedded::read_utf8_for` with the compile-time constants and
//! the checked-in bundle files.

use foundation_wasm_jsruntime::{
    DirectoryData, Embedded, BROWSER_MODULES, FOUNDATION_WASM_JS, FOUNDATION_WASM_UI_JS,
    INSPECTION_TOOL_MODULES,
};

#[test]
fn embedded_returns_the_greeting_bundles() {
    let embedded = Embedded;
    for (name, expected) in [
        ("bundle.js", &include_bytes!("../runtimes/bundle.js")[..]),
        (
            "bundle.tools.js",
            &include_bytes!("../runtimes/bundle.tools.js")[..],
        ),
    ] {
        let actual = embedded
            .read_utf8_for(name)
            .unwrap_or_else(|| panic!("missing embedded runtime {name}"));
        assert_eq!(actual, expected, "embedded bytes differ for {name}");
        assert_ne!(actual, Vec::<u8>::new(), "embedded runtime {name} is empty");
    }
}

#[test]
fn embedded_returns_every_browser_module() {
    let embedded = Embedded;
    for &(name, contents) in BROWSER_MODULES {
        let actual = embedded
            .read_utf8_for(name)
            .unwrap_or_else(|| panic!("missing embedded module {name}"));
        assert_eq!(
            actual,
            contents.as_bytes(),
            "embedded bytes differ for {name}"
        );
    }
    assert_eq!(
        embedded.read_utf8_for("foundation-wasm-ui.js").unwrap(),
        FOUNDATION_WASM_UI_JS.as_bytes(),
    );
}

#[test]
fn embedded_returns_every_inspection_module() {
    let embedded = Embedded;
    let inspect_dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../foundation_inspect/js");
    let mut inspect_count = 0usize;
    let mut tools_checked = false;
    for &(name, contents) in INSPECTION_TOOL_MODULES {
        if let Some(file) = name.strip_prefix("inspection/") {
            let source = inspect_dir.join(file);
            let expected = std::fs::read_to_string(&source).unwrap_or_else(|err| {
                panic!("missing inspection source {}: {err}", source.display())
            });
            assert_eq!(
                contents,
                expected,
                "embedded inspection module differs from {}",
                source.display()
            );
            inspect_count += 1;
        } else {
            let actual = embedded
                .read_utf8_for(name)
                .unwrap_or_else(|| panic!("missing embedded inspection module {name}"));
            assert_eq!(
                actual,
                contents.as_bytes(),
                "embedded bytes differ for {name}"
            );
            if name == "foundation-inspect-tools.js" {
                tools_checked = true;
            }
        }
    }
    assert!(tools_checked, "missing foundation-inspect-tools.js entry");
    assert_eq!(inspect_count, 5, "expected five foundation_inspect modules");
}

#[test]
fn core_runtime_is_available() {
    assert_ne!(FOUNDATION_WASM_JS, "");
}
