use std::{fs, path::Path, sync::Arc};

use foundation_context::{Ctx, MonotonicClock};
use foundation_i18n_build::{build_package, scan_package, CATALOG_OUTPUT, INDEX_OUTPUT};
use tempfile::TempDir;

fn write(root: &Path, path: &str, contents: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

fn package() -> TempDir {
    let root = tempfile::tempdir_in(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests")).unwrap();
    write(
        root.path(),
        "Cargo.toml",
        "[package]\nname = 'catalog-proof'\nversion = '0.0.1'\n",
    );
    write(root.path(), "src/lib.rs", "");
    root
}

#[test]
fn collects_only_complete_authored_patterns_from_rust() {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    let alias = ctx.alias("private-input");
    let private = alias.value();
    let root = package();
    write(
        root.path(),
        "src/lib.rs",
        &format!(
            r##"
#[cfg(feature = "alternate")]
fn alternate() {{ foundation_i18n::text!(&ctx, "Conditional"); }}
fn render() {{
    // foundation_i18n::text!(&ctx, "Comment");
    let _ = "foundation_i18n::text!(ctx, \"String\")";
    let _ = ::foundation_i18n::text!(&ctx, r#"File"#);
    let _ = foundation_i18n::text!(&ctx, "File");
    let _ = foundation_i18n::text!(
        &ctx,
        key = "display",
        "Show {{name}} at {{place}}",
        name = {private:?},
        place = foundation_i18n::text!(&ctx, "Nested"),
    );
}}
"##
        ),
    );
    let index = scan_package(root.path()).unwrap();
    let text = index.to_toml().unwrap();

    assert_eq!(index.messages.len(), 4);
    let file = index
        .messages
        .iter()
        .find(|entry| entry.key == "File")
        .unwrap();
    assert_eq!(file.locations.len(), 2);
    assert!(file
        .locations
        .iter()
        .all(|location| location.path == "src/lib.rs"));
    let display = index
        .messages
        .iter()
        .find(|entry| entry.key == "display")
        .unwrap();
    assert_eq!(display.arguments, ["name", "place"]);
    assert!(text.contains("Conditional"));
    assert!(text.contains("Nested"));
    assert!(!text.contains("Comment"));
    assert!(!text.contains(private));
    assert!(!text.contains(root.path().to_str().unwrap()));
}

#[test]
fn reports_conflicts_and_unsupported_syntax_at_the_call_site() {
    let root = package();
    for (source, expected) in [
        ("fn x() { foundation_i18n::text!(c, source); }", "string literal"),
        (
            "fn x() { foundation_i18n::text!(c, key = \"file\", \"File\"); foundation_i18n::text!(c, key = \"file\", \"Different\"); }",
            "conflicting key",
        ),
        (
            "fn x() { foundation_i18n::text!(c, \"{name}\", extra = 1); }",
            "unknown argument",
        ),
        (
            "fn x() { foundation_i18n::text!(c, \"{name}\"); }",
            "missing argument",
        ),
        (
            "fn x() { foundation_i18n::text!(c, \"{name\"); }",
            "malformed source pattern",
        ),
        (
            "use foundation_i18n::text as label;",
            "canonical",
        ),
        (
            "fn x() { opaque!(foundation_i18n::text!(c, \"File\")); }",
            "opaque macro",
        ),
    ] {
        write(root.path(), "src/lib.rs", source);
        let error = scan_package(root.path()).unwrap_err().to_string();
        assert!(error.starts_with("src/lib.rs:1:"), "{error}");
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn scans_declared_roots_and_excludes_child_packages_and_generated_sources() {
    let root = package();
    write(
        root.path(),
        "Cargo.toml",
        "[package]\nname = 'catalog-proof'\nversion = '0.0.1'\n\
         [lib]\npath = 'custom/start.rs'\n\
         [package.metadata.foundation-i18n]\nsource-roots = ['extra']\n",
    );
    write(
        root.path(),
        "custom/start.rs",
        "mod words; fn x() { foundation_i18n::text!(c, \"Start\"); }",
    );
    write(
        root.path(),
        "custom/words.rs",
        "fn x() { foundation_i18n::text!(c, \"Words\"); }",
    );
    write(
        root.path(),
        "extra/path.rs",
        "fn x() { foundation_i18n::text!(c, \"Extra\"); }",
    );
    write(root.path(), "extra/child/Cargo.toml", "[package]\n");
    write(root.path(), "extra/child/src/lib.rs", "this is not Rust");
    write(root.path(), "target/out/generated.rs", "this is not Rust");
    write(root.path(), "tests/ignored.rs", "this is not Rust");

    let index = scan_package(root.path()).unwrap();
    let keys: Vec<_> = index
        .messages
        .iter()
        .map(|entry| entry.key.as_str())
        .collect();
    assert_eq!(keys, ["Extra", "Start", "Words"]);
}

#[test]
fn regenerates_on_source_and_translation_changes_without_touching_input() {
    let root = package();
    let out = root.path().join("out");
    let locals = "i18n.locales.toml";
    let initial = "version = 1\n[locales.fr]\nFile = 'Fichier'\n";
    write(root.path(), locals, initial);
    write(
        root.path(),
        "src/lib.rs",
        "fn x() { foundation_i18n::text!(c, \"File\"); }",
    );
    let read = |name| fs::read_to_string(out.join(name)).unwrap();

    build_package(root.path(), &out).unwrap();
    let original = (read(INDEX_OUTPUT), read(CATALOG_OUTPUT));
    build_package(root.path(), &out).unwrap();
    assert_eq!(original, (read(INDEX_OUTPUT), read(CATALOG_OUTPUT)));
    assert_eq!(
        fs::read_to_string(root.path().join(locals)).unwrap(),
        initial
    );

    write(
        root.path(),
        "src/new.rs",
        "fn x() { foundation_i18n::text!(c, \"Added\"); }",
    );
    build_package(root.path(), &out).unwrap();
    assert!(read(INDEX_OUTPUT).contains("Added"));

    write(
        root.path(),
        "src/new.rs",
        "fn x() { foundation_i18n::text!(c, \"Edited\"); }",
    );
    build_package(root.path(), &out).unwrap();
    assert!(!read(INDEX_OUTPUT).contains("Added"));
    assert!(read(INDEX_OUTPUT).contains("Edited"));

    fs::remove_file(root.path().join("src/new.rs")).unwrap();
    build_package(root.path(), &out).unwrap();
    assert_eq!(read(INDEX_OUTPUT), original.0);

    let edited = "version = 1\n[locales.fr]\nFile = 'Dossier'\n[locales.ja]\nFile = 'ファイル'\n";
    write(root.path(), locals, edited);
    build_package(root.path(), &out).unwrap();
    assert_eq!(read(INDEX_OUTPUT), original.0);
    assert!(read(CATALOG_OUTPUT).contains("Dossier"));
    assert!(read(CATALOG_OUTPUT).contains("ファイル"));
    assert!(!read(CATALOG_OUTPUT).contains("Fichier"));
    assert_eq!(
        fs::read_to_string(root.path().join(locals)).unwrap(),
        edited
    );

    fs::remove_file(root.path().join(locals)).unwrap();
    build_package(root.path(), &out).unwrap();
    assert!(!read(CATALOG_OUTPUT).contains("Dossier"));
    assert!(!read(CATALOG_OUTPUT).contains("ファイル"));
}

#[test]
fn reports_translation_errors_with_locale_key_and_location() {
    let root = package();
    write(
        root.path(),
        "src/lib.rs",
        "fn x() { foundation_i18n::text!(c, key = \"file\", \"File {name}\", name = variable); }",
    );
    let out = root.path().join("out");

    for (key, translation, expected) in [
        ("file", "Fichier {other}", "unknown argument"),
        ("file", "Fichier", "missing argument"),
        ("file", "Fichier {name", "malformed translation pattern"),
        ("obsolete", "Fichier", "unknown key"),
    ] {
        write(
            root.path(),
            "i18n.locales.toml",
            &format!("version = 1\n[locales.fr]\n{key} = '{translation}'\n"),
        );
        let error = build_package(root.path(), &out).unwrap_err().to_string();
        assert!(error.starts_with("i18n.locales.toml:3:"), "{error}");
        assert!(error.contains("fr"), "{error}");
        assert!(error.contains(key), "{error}");
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn separates_packages_that_share_a_name() {
    let one = package();
    let two = package();
    let one_index = scan_package(one.path()).unwrap();
    let two_index = scan_package(two.path()).unwrap();
    assert_eq!(one_index.package, two_index.package);
    assert_ne!(one_index.namespace, two_index.namespace);
}

#[test]
fn scans_the_same_named_update_forms_as_the_compiler() {
    let root = package();
    write(
        root.path(),
        "src/lib.rs",
        r##"
fn render() {
    foundation_ui_runtime::html_add!(ctx, receiver, <p>Receiving text</p>);
    foundation_macros::html_add!(ctx, receiver, Some(&state), <p>State text</p>);
    foundation_ui_runtime::html_add!("#named", ctx, receiver, <p>Append text</p>);
    foundation_ui_runtime::html_add_before!("#named", Some("#anchor"), ctx, receiver, <p>Before text</p>);
    foundation_macros::html_add_after!("#named", None, ctx, receiver, <p>After text</p>);
    foundation_ui_runtime::html_swap!("#named", ctx, receiver, <p>Replacement text</p>);
    foundation_ui_runtime::html_remove!("#named", ctx, receiver);
    foundation_macros::html_view!(state = state, <p>View state text</p>);
    foundation_ui_runtime::html!(ctx, receiver, <p>Frame text</p>);
    foundation_macros::html!(ctx, receiver, <Button>Core text</Button>);
    foundation_macros::html!(ctx, receiver, <p>Potential legacy text</p>);
}
"##,
    );
    let index = scan_package(root.path()).unwrap();
    let keys: Vec<_> = index
        .messages
        .iter()
        .map(|item| item.key.as_str())
        .collect();
    assert_eq!(
        keys,
        [
            "After text",
            "Append text",
            "Before text",
            "Core text",
            "Frame text",
            "Receiving text",
            "Replacement text",
            "State text",
            "View state text",
        ]
    );
}

#[test]
fn scans_rust_inputs_and_excludes_scripts_styles_and_events() {
    let root = package();
    write(
        root.path(),
        "src/lib.rs",
        r#"
fn render() {
    ::foundation_macros::html_view! {
        <div>
            <script>"script source" {foundation_i18n::text!(ctx, "Ignored script")}</script>
            <style>"style source" {foundation_i18n::text!(ctx, "Ignored style")}</style>
            <article primal:onclick={|| foundation_i18n::text!(ctx, "Ignored event")}>
                <input value="data value" title=[foundation_i18n::text!(ctx, "Static attribute")] />
                <span translate="yes" title={foundation_i18n::text!(ctx, "Dynamic attribute")}>Caption</span>
                <span translate="no">Raw text</span>
            </article>
            <Either condition={let _ = foundation_i18n::text!(ctx, "Condition"); true}>
                <Left><div>Same text</div></Left>
                <Right><div>Same text</div></Right>
            </Either>
            <Fragment>{foundation_macros::html!(<p>Fragment text</p>)}</Fragment>
        </div>
    };
    foundation_macros::html! {
        ctx, receiver,
        <div>
            <Show when={visible}>{foundation_i18n::text!(ctx, "Show content")}</Show>
            <For each={rows} key={key} render={|_| foundation_macros::html!(<p>Row label</p>)} />
        </div>
    };
}
"#,
    );
    let index = scan_package(root.path()).unwrap();
    let keys: Vec<_> = index
        .messages
        .iter()
        .map(|item| item.key.as_str())
        .collect();
    assert_eq!(
        keys,
        [
            "Caption",
            "Condition",
            "Dynamic attribute",
            "Fragment text",
            "Row label",
            "Same text",
            "Show content",
            "Static attribute",
        ]
    );
    let repeated = index
        .messages
        .iter()
        .find(|item| item.key == "Same text")
        .unwrap();
    assert_eq!(repeated.locations.len(), 2);
    assert_eq!(repeated.locations[0].line + 1, repeated.locations[1].line);
}

#[test]
fn reports_template_syntax_errors_with_the_rust_location() {
    let root = package();
    for (source, expected) in [
        (
            "use foundation_ui_runtime::html; fn run() { html!(<p>File</p>); }",
            "qualified template macro path",
        ),
        (
            "use foundation_macros::{html_swap as replace, html_view};",
            "qualified template macro path",
        ),
        (
            "use foundation_ui_runtime::*;",
            "qualified template macro path",
        ),
        (
            "fn run() { foundation_ui_runtime::html!(<p>File</b>); }",
            "expected closing",
        ),
        (
            "fn run() { foundation_ui_runtime::html_swap!(ctx, <p>File</p>); }",
            "invalid arguments",
        ),
        (
            "fn run() { opaque!(foundation_macros::html!(<p>File</p>)); }",
            "opaque macro",
        ),
        (
            "fn run() { foundation_ui_runtime::html!(<p>\"File {name}\"</p>); }",
            "template message has no argument",
        ),
    ] {
        write(root.path(), "src/lib.rs", source);
        let error = scan_package(root.path()).unwrap_err().to_string();
        assert!(error.starts_with("src/lib.rs:1:"), "{error}");
        assert!(error.contains(expected), "{error}");
    }
}

type LocaleMap = std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>>;

const LOCALE_FILES: [&str; 2] = ["i18n.locales.toml", "i18n.locales.json"];
const DEFAULT_LOCALES: [&str; 5] = ["en", "fr", "ja", "yue", "zh"];

fn read_locale_outputs(out: &Path) -> [String; 2] {
    LOCALE_FILES.map(|name| fs::read_to_string(out.join(name)).unwrap())
}

fn parse_locale_outputs(out: &Path) -> LocaleMap {
    let [toml, json] = read_locale_outputs(out);
    let toml: LocaleMap = toml::from_str(&toml).unwrap();
    let json: LocaleMap = serde_json::from_str(&json).unwrap();
    assert_eq!(toml, json);
    toml
}

#[test]
fn exports_the_same_source_first_map_for_both_formats() {
    let root = package();
    let out = root.path().join("out");
    let source_with_punctuation = "Say \"hi\"\n文件 {name}";
    let missing = "Missing";
    write(
        root.path(),
        "src/lib.rs",
        r#"fn x() {
            foundation_i18n::text!(c, "File");
            foundation_i18n::text!(c, "Hidden");
            foundation_i18n::text!(c, "Missing");
            foundation_i18n::text!(c, "version");
            foundation_i18n::text!(c, key = "greeting", "Say \"hi\"\n文件 {name}", name = private);
        }"#,
    );

    build_package(root.path(), &out).unwrap();
    let untranslated = parse_locale_outputs(&out);
    assert_eq!(untranslated.len(), 5);
    for (source, translations) in &untranslated {
        assert_eq!(
            translations.keys().map(String::as_str).collect::<Vec<_>>(),
            DEFAULT_LOCALES
        );
        assert!(translations.values().all(|pattern| pattern == source));
    }

    let reviewed = r#"# Keep the translator's notes.
["File"]
fr = "Fichier"
fr-CA = "Dossier"
ja = "ファイル"
yue = "檔案"
zh = "文件"
de = "Datei"

["Hidden"]
fr = ""

[version]
ja = "バージョン"

["Say \"hi\"\n文件 {name}"]
fr = "{name} dit \"bonjour\"\n文件"
"#;
    write(root.path(), LOCALE_FILES[0], reviewed);
    build_package(root.path(), &out).unwrap();
    let original = read_locale_outputs(&out);
    let catalog = parse_locale_outputs(&out);
    assert_eq!(catalog["File"]["fr"], "Fichier");
    assert_eq!(catalog["File"]["fr-CA"], "Dossier");
    assert_eq!(catalog["File"]["ja"], "ファイル");
    assert_eq!(catalog["File"]["yue"], "檔案");
    assert_eq!(catalog["File"]["zh"], "文件");
    assert_eq!(catalog["File"]["de"], "Datei");
    assert_eq!(catalog["Hidden"]["fr"], "");
    assert_eq!(catalog["version"]["ja"], "バージョン");
    assert_eq!(catalog[missing]["fr"], missing);
    assert_eq!(
        catalog[source_with_punctuation]["fr"],
        "{name} dit \"bonjour\"\n文件"
    );
    for row in catalog.values() {
        assert!(DEFAULT_LOCALES.iter().all(|tag| row.contains_key(*tag)));
    }

    build_package(root.path(), &out).unwrap();
    assert_eq!(read_locale_outputs(&out), original);
    assert_eq!(
        fs::read_to_string(root.path().join(LOCALE_FILES[0])).unwrap(),
        reviewed
    );

    fs::remove_file(root.path().join(LOCALE_FILES[0])).unwrap();
    for (name, contents) in LOCALE_FILES.into_iter().zip(&original) {
        write(root.path(), name, contents);
        build_package(root.path(), &out).unwrap();
        assert_eq!(read_locale_outputs(&out), original);
        assert_eq!(
            fs::read_to_string(root.path().join(name)).unwrap(),
            *contents
        );
        fs::remove_file(root.path().join(name)).unwrap();
    }

    write(root.path(), LOCALE_FILES[0], "[File]\nfr = 'Fichier'\n");
    build_package(root.path(), &out).unwrap();
    let partial = parse_locale_outputs(&out);
    assert_eq!(partial["File"]["fr"], "Fichier");
    for key in ["de", "fr-CA"] {
        assert!(!partial["File"].contains_key(key));
    }
    assert_eq!(partial["File"]["ja"], "File");

    fs::remove_file(root.path().join(LOCALE_FILES[0])).unwrap();
    build_package(root.path(), &out).unwrap();
    assert_eq!(parse_locale_outputs(&out), untranslated);
}

#[test]
fn exports_an_empty_map_when_there_are_no_messages() {
    let root = package();
    let out = root.path().join("out");
    build_package(root.path(), &out).unwrap();
    assert!(parse_locale_outputs(&out).is_empty());
}

#[test]
fn distinguishes_messages_that_share_the_same_source_text() {
    let root = package();
    let out = root.path().join("out");
    let source = r#"fn x() {
        foundation_i18n::text!(c, key = "file-command", "File");
        foundation_i18n::text!(c, key = "file-tool", "File");
    }"#;
    write(root.path(), "src/lib.rs", source);
    write(
        root.path(),
        LOCALE_FILES[0],
        "[file-command]\nfr = 'Fichier'\n[file-tool]\nfr = 'Lime'\n",
    );
    build_package(root.path(), &out).unwrap();
    let catalog = parse_locale_outputs(&out);
    assert!(!catalog.contains_key("File"));
    assert_eq!(catalog["file-command"]["fr"], "Fichier");
    assert_eq!(catalog["file-tool"]["fr"], "Lime");
    assert_eq!(catalog["file-tool"]["yue"], "File");

    write(
        root.path(),
        "src/lib.rs",
        &format!(
            "{source}\nfn y() {{ foundation_i18n::text!(c, key = \"other\", \"file-tool\"); }}"
        ),
    );
    let error = build_package(root.path(), &out).unwrap_err().to_string();
    assert!(error.starts_with("src/lib.rs:"), "{error}");
    assert!(
        error.contains("ambiguous output key \"file-tool\""),
        "{error}"
    );
}

#[test]
fn rejects_invalid_source_first_input_before_replacing_locale_outputs() {
    let root = package();
    let out = root.path().join("out");
    write(
        root.path(),
        "src/lib.rs",
        r#"fn x() { foundation_i18n::text!(c, "File {name}", name = private); }"#,
    );
    build_package(root.path(), &out).unwrap();
    let original = read_locale_outputs(&out);

    for (file, contents, diagnostic) in [
        (
            LOCALE_FILES[0],
            "[\"File {name}\"]\nfr = 'Fichier {other}'\n",
            "unknown argument",
        ),
        (
            LOCALE_FILES[0],
            "[\"File {name}\"]\nfr = 'Fichier'\n",
            "missing argument",
        ),
        (
            LOCALE_FILES[0],
            "[\"File {name}\"]\nfr = 'Fichier {name'\n",
            "malformed translation pattern",
        ),
        (
            LOCALE_FILES[0],
            "[\"File {name}\"]\nfr_CA = 'Fichier {name}'\n",
            "invalid locale",
        ),
        (
            LOCALE_FILES[0],
            "[\"File {name}\"]\nfr = 1\n",
            "locale \"fr\", key \"File {name}\"",
        ),
        (
            LOCALE_FILES[1],
            "{\n\"Obsolete\": {\"fr\": \"Fichier\"}\n}",
            "unknown key",
        ),
        (
            LOCALE_FILES[1],
            "{\n\"File {name}\": {\"fr\": \"Fichier {other}\"}\n}",
            "unknown argument",
        ),
        (
            LOCALE_FILES[1],
            "{\n\"File {name}\": {\"fr\": 1}\n}",
            "locale \"fr\", key \"File {name}\"",
        ),
        (
            LOCALE_FILES[1],
            "{\n\"File {name}\": {\"fr\": \"Fichier {name}\", \"fr\": \"Dossier {name}\"}\n}",
            "duplicate key",
        ),
        (
            LOCALE_FILES[1],
            "{\n\"File {name}\": {\"fr\": \"Fichier {name}\", \"FR\": \"Dossier {name}\"}\n}",
            "duplicate locale",
        ),
        (
            LOCALE_FILES[1],
            "{\n\"File {name}\": {}, \"File {name}\": {}\n}",
            "duplicate key",
        ),
    ] {
        write(root.path(), file, contents);
        let error = build_package(root.path(), &out).unwrap_err().to_string();
        assert!(error.starts_with(&format!("{file}:2:")), "{error}");
        assert!(error.contains(diagnostic), "{error}");
        assert_eq!(read_locale_outputs(&out), original);
        fs::remove_file(root.path().join(file)).unwrap();
    }
}

#[test]
fn rejects_conflicting_catalog_paths_and_protects_input_from_aliased_output() {
    let root = package();
    let out = root.path().join("out");
    let reviewed = "# Keep this note.\n[File]\nfr = 'Fichier'\n";
    write(
        root.path(),
        "src/lib.rs",
        r#"fn x() { foundation_i18n::text!(c, "File"); }"#,
    );
    write(root.path(), LOCALE_FILES[0], reviewed);
    write(root.path(), LOCALE_FILES[1], "{}");

    let error = build_package(root.path(), &out).unwrap_err().to_string();
    assert!(error.contains("conflicting catalog inputs"), "{error}");
    for file in LOCALE_FILES {
        assert!(error.contains(file), "{error}");
    }
    fs::remove_file(root.path().join(LOCALE_FILES[1])).unwrap();

    let alias = root.path().join("src").join("..");
    let error = build_package(root.path(), &alias).unwrap_err().to_string();
    assert!(error.contains(LOCALE_FILES[0]), "{error}");
    assert_eq!(
        fs::read_to_string(root.path().join(LOCALE_FILES[0])).unwrap(),
        reviewed
    );
    assert!(!root.path().join(LOCALE_FILES[1]).exists());
}

#[test]
fn reports_the_path_when_a_locale_output_cannot_be_written() {
    let root = package();
    let out = root.path().join("out");
    write(
        root.path(),
        "src/lib.rs",
        r#"fn x() { foundation_i18n::text!(c, "File"); }"#,
    );
    write(root.path(), LOCALE_FILES[0], "[File]\nfr = 'Fichier'\n");
    build_package(root.path(), &out).unwrap();
    let original_toml = fs::read_to_string(out.join(LOCALE_FILES[0])).unwrap();

    write(root.path(), LOCALE_FILES[0], "[File]\nfr = 'Dossier'\n");
    let blocked = out.join(LOCALE_FILES[1]);
    fs::remove_file(&blocked).unwrap();
    fs::create_dir(&blocked).unwrap();
    let error = build_package(root.path(), &out).unwrap_err().to_string();
    assert!(
        error.starts_with(&format!("{}:", blocked.display())),
        "{error}"
    );
    assert_eq!(
        fs::read_to_string(out.join(LOCALE_FILES[0])).unwrap(),
        original_toml
    );
}
