use foundation_ui_wire::{
    first_platform_family, font_families, for_each_font_family, for_each_platform_candidate,
    generic_family_candidates, is_css_generic_keyword, resolve_primary_family, FamilyName,
    FontPlatform,
};

#[test]
fn parses_css_font_family_stack_without_allocating_on_common_path() {
    let stack = r#"  Inter , "Noto Sans SC", 'ACME, Inc', monospace, sans-serif, serif, system-ui, emoji  "#;
    let parsed: Vec<FamilyName<'_>> = font_families(stack).collect();
    assert_eq!(
        parsed,
        vec![
            FamilyName::Named("Inter"),
            FamilyName::Named("Noto Sans SC"),
            FamilyName::Named("ACME, Inc"),
            FamilyName::Monospace,
            FamilyName::SansSerif,
            FamilyName::Serif,
            FamilyName::SystemUi,
            FamilyName::Emoji,
        ]
    );
}

#[test]
fn quoted_generic_keywords_stay_named_and_bare_keywords_ignore_case() {
    let parsed: Vec<FamilyName<'_>> = font_families(
        r#""monospace", 'serif', Monospace, SANS-SERIF, System-UI, -apple-system, BlinkMacSystemFont, UI-Rounded"#,
    )
    .collect();
    assert_eq!(
        parsed,
        vec![
            FamilyName::Named("monospace"),
            FamilyName::Named("serif"),
            FamilyName::Monospace,
            FamilyName::SansSerif,
            FamilyName::SystemUi,
            FamilyName::SystemUi,
            FamilyName::SystemUi,
            FamilyName::Rounded,
        ]
    );
}

#[test]
fn decodes_escaped_quoted_names_and_skips_empty_entries() {
    let mut names = Vec::new();
    for_each_font_family(r#" , "Font \"Quoted\" Name", 'A\\B',  "#, |family| {
        if let FamilyName::Named(name) = family {
            names.push(name.to_owned());
        }
    });
    assert_eq!(names, vec![r#"Font "Quoted" Name"#, r"A\B"]);
}

#[test]
fn maps_generic_families_per_platform_with_latin_safe_windows_monospace() {
    assert_eq!(
        generic_family_candidates(FamilyName::Monospace, FontPlatform::MacOs)[0],
        "Menlo"
    );
    assert_eq!(
        generic_family_candidates(FamilyName::Monospace, FontPlatform::Windows),
        &["Cascadia Mono", "Consolas", "Courier New"]
    );
    assert_eq!(
        generic_family_candidates(FamilyName::Emoji, FontPlatform::MacOs),
        &["Apple Color Emoji"]
    );
    assert_eq!(
        generic_family_candidates(FamilyName::Emoji, FontPlatform::Windows),
        &["Segoe UI Emoji"]
    );
    assert_eq!(
        generic_family_candidates(FamilyName::Named("Inter"), FontPlatform::Linux),
        &[] as &[&str]
    );
}

#[test]
fn resolves_first_installed_candidate_and_primary_fallback() {
    let resolved = resolve_primary_family(
        "MissingFont, monospace",
        FontPlatform::Windows,
        |candidate| candidate.eq_ignore_ascii_case("Consolas"),
    );
    assert_eq!(resolved.as_deref(), Some("Consolas"));

    let mut all = Vec::new();
    for_each_platform_candidate("Custom, serif", FontPlatform::MacOs, |candidate| {
        all.push(candidate.to_owned());
    });
    assert_eq!(all, vec!["Custom", "Times New Roman", "Times", "Georgia"]);

    assert_eq!(
        first_platform_family("monospace", FontPlatform::MacOs).as_deref(),
        Some("Menlo")
    );
    assert_eq!(
        first_platform_family("monospace", FontPlatform::Windows).as_deref(),
        Some("Cascadia Mono")
    );
    assert!(is_css_generic_keyword("system-ui"));
    assert!(is_css_generic_keyword("EMOJI"));
    assert!(!is_css_generic_keyword("Inter"));
}
