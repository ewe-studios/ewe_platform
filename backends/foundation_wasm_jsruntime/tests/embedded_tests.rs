//! WHY: The embedded handle and the named constants must return the same bytes.
//! A host chooses one form, and both forms feed the same runtime interface.
//!
//! WHAT: Compare `Embedded::read_utf8_for` with the compile-time constants and
//! the checked-in bundle files.

use foundation_wasm_jsruntime::{
    EmbeddableDirectory, Embedded, BROWSER_MODULES, FOUNDATION_WASM_JS, FOUNDATION_WASM_UI_JS,
    INSPECTION_TOOL_MODULES,
};

#[test]
fn embedded_returns_the_greeting_bundles() {
    let embedded = Embedded::default();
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
        assert!(!actual.is_empty(), "embedded runtime {name} is empty");
    }
}

#[test]
fn embedded_returns_every_browser_module() {
    let embedded = Embedded::default();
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
    let embedded = Embedded::default();
    for &(name, contents) in INSPECTION_TOOL_MODULES {
        let actual = embedded
            .read_utf8_for(name)
            .unwrap_or_else(|| panic!("missing embedded inspection module {name}"));
        assert_eq!(
            actual,
            contents.as_bytes(),
            "embedded bytes differ for {name}"
        );
    }
}

#[test]
fn core_runtime_is_available() {
    assert!(!FOUNDATION_WASM_JS.is_empty());
}
