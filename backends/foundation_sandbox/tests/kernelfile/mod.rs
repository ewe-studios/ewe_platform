use std::path::PathBuf;

use foundation_sandbox::native::artifacts::kernelfile::Kernelfile;

const URL: &str = "https://example.test/linux-source.tar.xz";
const SHA: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

#[test]
fn parses_checked_source_and_ordered_fragments() {
    let recipe = Kernelfile::parse(
        "FROM linux:6.1.155\nPROFILE firecracker/x86_64\nCONFIG ./first.config\nCONFIG second.config\n",
    )
    .expect("checked recipe");
    assert_eq!(recipe.source_version.as_deref(), Some("6.1.155"));
    assert_eq!(recipe.source_sha256.as_deref().map(str::len), Some(64));
    assert_eq!(
        recipe.fragments,
        vec![
            (3, PathBuf::from("./first.config")),
            (4, PathBuf::from("second.config")),
        ]
    );
}

#[test]
fn parses_literal_address_with_optional_checksum() {
    let plain = Kernelfile::parse(&format!("FROM \"{URL}\"\nPROFILE firecracker/x86_64\n"))
        .expect("literal source");
    assert_eq!(plain.source_url, URL);
    assert!(plain.source_sha256.is_none());
    assert!(plain.source_version.is_none());

    let checked = Kernelfile::parse(&format!(
        "FROM \"{URL}\" WITH_SHA {}\nPROFILE firecracker/x86_64\n",
        SHA.to_ascii_uppercase()
    ))
    .expect("literal source with checksum");
    assert_eq!(checked.source_url, URL);
    assert_eq!(checked.source_sha256.as_deref(), Some(SHA));
}

#[test]
fn rejects_invalid_recipe_at_its_line() {
    for invalid in [
        format!("FROM \"{URL}\" WITH_SHA short"),
        format!("FROM \"{URL}\" WITH_SHA {}", "g".repeat(64)),
        format!("FROM \"{URL}\" WITH_SHA {SHA} extra"),
        format!("FROM {URL}"),
        "FROM \"https://example.test/linux-$linux_version.tar.xz\"".into(),
        "FROM \"http://example.test/linux-source.tar.xz\"".into(),
    ] {
        let error = Kernelfile::parse(&format!("# comment\n{invalid}\nPROFILE firecracker/x86_64"))
            .expect_err("invalid recipe");
        assert!(error.to_string().contains("line 2"), "{invalid}: {error}");
    }
}
