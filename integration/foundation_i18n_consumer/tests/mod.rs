use std::{collections::BTreeMap, sync::Arc};

use foundation_context::{Ctx, MonotonicClock};
use foundation_i18n::{Message, MessageKey, RenderLanguage};
use foundation_i18n_consumer::{file_command, hidden_command, photo_counter, set_language};

#[test]
fn both_cargo_locale_files_match_the_compiled_catalog() {
    type LocaleMap = BTreeMap<String, BTreeMap<String, String>>;
    let toml: LocaleMap =
        toml::from_str(include_str!(concat!(env!("OUT_DIR"), "/i18n.locales.toml"))).unwrap();
    let json: LocaleMap =
        serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/i18n.locales.json"))).unwrap();
    assert_eq!(toml, json);
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    for (tag, expected) in [
        ("en", "File"),
        ("fr", "Fichier"),
        ("ja", "ファイル"),
        ("yue", "檔案"),
        ("zh", "文件"),
        ("zh-Hant", "檔案"),
    ] {
        assert_eq!(toml["File"][tag], expected);
        set_language(&ctx, tag);
        assert_eq!(file_command(&ctx), expected);
    }
    set_language(&ctx, "zh-Hant-TW");
    assert_eq!(file_command(&ctx), toml["File"]["zh-Hant"]);
    assert_eq!(
        toml["Photo {current} of {total}"]["ja"],
        "{total}枚中{current}枚目"
    );
    assert_eq!(toml["Hidden"]["fr"], "");
    assert_eq!(toml["Template heading"]["ar"], "الأوامر");
}

#[test]
fn resolves_the_generated_catalog_in_the_selected_language() {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    let photo = ctx.alias("photo");
    let total = ctx.alias("total");
    let name = format!("{{total}}{}", photo.value());

    set_language(&ctx, "fr-CA");
    assert_eq!(file_command(&ctx), "Fichier");
    assert_eq!(hidden_command(&ctx), "");
    assert_eq!(
        photo_counter(&ctx, &name, total.value()),
        format!("Photo {name} of {}", total.value())
    );

    set_language(&ctx, "ja");
    assert_eq!(
        photo_counter(&ctx, &name, total.value()),
        format!("{}枚中{name}枚目", total.value())
    );
}

#[test]
fn keeps_a_catalog_in_its_own_package_and_source_revision() {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    set_language(&ctx, "fr");
    let language = ctx.get::<RenderLanguage>().unwrap();

    let other_package = Message::from_key(MessageKey::from_source("other.package", "File"));
    assert_eq!(language.resolve(&other_package), "File");
    let changed_source = Message::from_key(MessageKey::new(
        "foundation.test.catalog-consumer",
        "File",
        "New File",
    ));
    assert_eq!(language.resolve(&changed_source), "New File");
}

mod templates;
