//! Check that local browser examples use the same assets as desktop examples.

#[path = "../../../src/media_files.rs"]
mod media_files;

#[test]
fn web_build_includes_each_shared_media_file() {
    let web = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("web");
    for name in media_files::MEDIA_FILES {
        let source = web.join("explorer-media").join(name);
        let output = web.join("dist/explorer-media").join(name);
        let expected = std::fs::read(&source)
            .unwrap_or_else(|error| panic!("Read {}. {error}", source.display()));
        let actual = std::fs::read(&output)
            .unwrap_or_else(|error| panic!("Read {}. {error}", output.display()));
        assert!(expected == actual, "The web build changes {name}");
    }
}
