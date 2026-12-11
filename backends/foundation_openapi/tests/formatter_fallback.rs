//! What the generator does when `rustfmt` is absent.
//!
//! WHY: the release toolchain installs with `--profile minimal`, so it has no
//! `rustfmt` binary. A build script that calls the generator then failed and
//! stopped the Publish dry-run (issue #2021).
//!
//! WHAT: force the in-process formatter, generate one small spec, and check
//! that every generated file is valid Rust and already in the formatter's
//! canonical form.

use foundation_openapi::unified::{AnalysisOptions, Formatter, Formatting, UnifiedGenerator};
use std::path::{Path, PathBuf};

/// Every `*.rs` file under `dir`, in path order.
fn rust_files(dir: &Path) -> Vec<PathBuf> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                out.push(path);
            }
        }
    }
    let mut files = Vec::new();
    walk(dir, &mut files);
    files.sort();
    files
}

/// A spec with one endpoint and one response schema.
fn spec() -> serde_json::Value {
    serde_json::json!({
        "openapi": "3.0.0",
        "info": {"title": "fallback", "version": "1"},
        "servers": [{"url": "http://localhost"}],
        "paths": {
            "/things": {"get": {
                "operationId": "ThingsGet",
                "responses": {"200": {"description": "ok", "content": {"application/json": {
                    "schema": {"type": "object", "properties": {"id": {"type": "integer"}}}
                }}}}
            }}
        }
    })
}

#[test]
fn in_process_formatter_writes_canonical_parseable_rust() {
    let out = std::env::temp_dir().join(format!(
        "foundation_openapi_format_fallback_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos())
    ));
    let crate_src = out.join("src");
    let formatting = UnifiedGenerator::new(out.clone())
        .with_provider_dir(crate_src.clone())
        .with_formatter(Formatter::InProcess)
        .generate("fallback", &spec().to_string(), &AnalysisOptions::default())
        .expect("generation succeeds when rustfmt is absent");
    assert_eq!(
        formatting,
        Formatting::Fallback,
        "the forced path reports the in-process formatter"
    );

    let files = rust_files(&crate_src);
    assert!(!files.is_empty(), "generated at least one Rust file");
    for path in files {
        let source = std::fs::read_to_string(&path).expect("read generated file");
        let parsed = syn::parse_file(&source)
            .unwrap_or_else(|e| panic!("{} is not valid Rust: {e}", path.display()));
        assert_eq!(
            prettyplease::unparse(&parsed),
            source,
            "{} is in the in-process formatter's canonical form",
            path.display()
        );
    }
    std::fs::remove_dir_all(&out).expect("clean up");
}
