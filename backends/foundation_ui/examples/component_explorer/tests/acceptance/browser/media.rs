//! Check that local browser examples use the same assets as desktop examples.

#[test]
fn web_build_includes_each_shared_media_file() {
    let media = foundation_ui::stories::ExplorerMedia::directory();
    let web = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("web");
    for (name, expected) in media.entries() {
        let output = web.join("dist/explorer-media").join(name);
        let actual = std::fs::read(&output)
            .unwrap_or_else(|error| panic!("Read {}. {error}", output.display()));
        assert!(
            expected == actual.as_slice(),
            "The web build changes {name}"
        );
    }
}
