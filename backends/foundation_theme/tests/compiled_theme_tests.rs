//! Tests for pre-compiled native themes, `CalcOp` evaluation, and `ThemeEvalContext`.

use foundation_theme::GeneratedTheme;
use foundation_theme::compiled::{
    CalcOp, CompiledNativeTheme, CompiledProp, Cow, KnownProp, PropKey, Rgba8, StyleKeyword,
    StyleValue, StyleValuePair, ThemeEvalContext, compile_prop, parse_style_value,
    sort_compiled_props,
};

#[test]
fn rgba8_parses_all_hex_widths_and_packs_u32() {
    assert_eq!(Rgba8::parse_hex("#fff"), Some(Rgba8::rgb(255, 255, 255)));
    assert_eq!(
        Rgba8::parse_hex("#0f8a"),
        Some(Rgba8::new(0, 255, 136, 170))
    );
    assert_eq!(Rgba8::parse_hex("#10b981"), Some(Rgba8::rgb(16, 185, 129)));
    assert_eq!(
        Rgba8::parse_hex("#0A0A0AB3"),
        Some(Rgba8::new(10, 10, 10, 179))
    );
    assert_eq!(Rgba8::new(0x12, 0x34, 0x56, 0x78).to_u32(), 0x1234_5678);
    assert_eq!(Rgba8::parse_hex("not-a-color"), None);
    assert_eq!(Rgba8::parse_hex("#12345"), None);
}

#[test]
fn known_prop_specificity_matches_desktop_tiers_and_sorts_deterministically() {
    assert_eq!(KnownProp::Padding.specificity(), 0);
    assert_eq!(KnownProp::PaddingNarrow.specificity(), 1);
    assert_eq!(KnownProp::FontSizeNarrow.specificity(), 1);
    assert_eq!(KnownProp::WidthWide.specificity(), 1);
    assert_eq!(KnownProp::MinWidthWide.specificity(), 1);
    assert_eq!(KnownProp::PaddingHorizontal.specificity(), 2);
    assert_eq!(KnownProp::BorderRadiusTop.specificity(), 2);
    assert_eq!(KnownProp::PaddingTop.specificity(), 3);
    assert_eq!(KnownProp::TopRuleWidth.specificity(), 3);

    let mut props = vec![
        compile_prop("padding-top", "4", "4"),
        compile_prop("padding-horizontal", "8", "8"),
        compile_prop("padding-narrow", "12", "12"),
        compile_prop("padding", "16", "16"),
    ];
    sort_compiled_props(&mut props);

    let keys: Vec<&str> = props.iter().map(|p| p.key.as_str()).collect();
    assert_eq!(
        keys,
        vec![
            "padding",
            "padding-narrow",
            "padding-horizontal",
            "padding-top"
        ]
    );
}

#[test]
fn parse_and_resolve_units_with_theme_eval_context() {
    let ctx = ThemeEvalContext {
        dark: false,
        root_font_size: 16.0,
        parent_font_size: 20.0,
        viewport_width: 1200.0,
        viewport_height: 800.0,
        container_size: 400.0,
    };

    let width_key = PropKey::Known(KnownProp::Width);
    assert_eq!(
        parse_style_value(&width_key, "24px").resolve_points(&ctx),
        Some(24.0)
    );
    assert_eq!(
        parse_style_value(&width_key, "50%").resolve_points(&ctx),
        Some(200.0)
    );
    assert_eq!(
        parse_style_value(&width_key, "2rem").resolve_points(&ctx),
        Some(32.0)
    );
    assert_eq!(
        parse_style_value(&width_key, "1.5em").resolve_points(&ctx),
        Some(30.0)
    );
    assert_eq!(
        parse_style_value(&width_key, "25vw").resolve_points(&ctx),
        Some(300.0)
    );
    assert_eq!(
        parse_style_value(&width_key, "10vh").resolve_points(&ctx),
        Some(80.0)
    );

    assert_eq!(
        parse_style_value(&PropKey::Known(KnownProp::WidthPercent), "50"),
        StyleValue::Percent(50.0)
    );
    assert_eq!(
        parse_style_value(&PropKey::Known(KnownProp::GridColumns), "3"),
        StyleValue::Int(3)
    );
    assert_eq!(
        parse_style_value(&PropKey::Known(KnownProp::Opacity), "0.5"),
        StyleValue::Number(0.5)
    );
    assert_eq!(
        parse_style_value(&PropKey::Known(KnownProp::FillWidth), "true"),
        StyleValue::Bool(true)
    );
    assert_eq!(
        parse_style_value(&PropKey::Known(KnownProp::Overflow), "hidden"),
        StyleValue::Keyword(StyleKeyword::Hidden)
    );
    assert_eq!(
        parse_style_value(&PropKey::Known(KnownProp::Padding), "8px 12px 16px 20px"),
        StyleValue::FourPoints([8.0, 12.0, 16.0, 20.0])
    );
}

#[test]
fn calc_min_max_clamp_compile_to_postfix_and_evaluate_zero_alloc() {
    let ctx = ThemeEvalContext {
        dark: false,
        root_font_size: 16.0,
        parent_font_size: 16.0,
        viewport_width: 1000.0,
        viewport_height: 800.0,
        container_size: 500.0,
    };
    let key = PropKey::Known(KnownProp::Width);

    let sub = parse_style_value(&key, "calc(100% - 16px)");
    assert_eq!(
        sub,
        StyleValue::Calc(Cow::Borrowed(&[
            CalcOp::PushPercent(100.0),
            CalcOp::PushPoints(16.0),
            CalcOp::Sub,
        ]))
    );
    assert_eq!(sub.resolve_points(&ctx), Some(484.0));

    let add = parse_style_value(&key, "calc(2rem + 8px)");
    assert_eq!(add.resolve_points(&ctx), Some(40.0));

    let min_val = parse_style_value(&key, "min(100%, 320px)");
    assert_eq!(min_val.resolve_points(&ctx), Some(320.0));

    let max_val = parse_style_value(&key, "max(20vw, 240px)");
    assert_eq!(max_val.resolve_points(&ctx), Some(240.0));

    let clamp_low = parse_style_value(&key, "clamp(120px, 10vw, 400px)");
    assert_eq!(clamp_low.resolve_points(&ctx), Some(120.0));

    let clamp_mid = parse_style_value(&key, "clamp(120px, 25vw, 400px)");
    assert_eq!(clamp_mid.resolve_points(&ctx), Some(250.0));

    let clamp_high = parse_style_value(&key, "clamp(120px, 50vw, 400px)");
    assert_eq!(clamp_high.resolve_points(&ctx), Some(400.0));

    // Unsupported CSS functions fall back cleanly to StyleValue::Text.
    let fallback = parse_style_value(&key, "calc(var(--gap) + 8px)");
    assert_eq!(fallback.as_text(), Some("calc(var(--gap) + 8px)"));
    assert_eq!(fallback.resolve_points(&ctx), None);
}

#[cfg(feature = "native-manifest")]
#[test]
fn from_json_and_compute_materialize_light_and_dark_themes() {
    let compiled = CompiledNativeTheme::from_json(
        r##"{
            "panel": {
                "padding-top": ["4", "4"],
                "padding": ["16", "16"],
                "background": ["#ffffff", "#171717"],
                "width": ["calc(100% - 24px)", "calc(100% - 24px)"],
                "font-size": ["1.5rem", "1.5rem"]
            }
        }"##,
    )
    .expect("parse compiled native theme");

    // Verify pre-sorted specificity order.
    let panel_props = compiled.class("panel").expect("panel class");
    let pos_padding = panel_props
        .iter()
        .position(|p| p.key == PropKey::Known(KnownProp::Padding))
        .expect("padding");
    let pos_padding_top = panel_props
        .iter()
        .position(|p| p.key == PropKey::Known(KnownProp::PaddingTop))
        .expect("padding-top");
    assert!(pos_padding < pos_padding_top);

    let light_ctx = ThemeEvalContext {
        dark: false,
        root_font_size: 16.0,
        parent_font_size: 16.0,
        viewport_width: 1200.0,
        viewport_height: 800.0,
        container_size: 600.0,
    };
    let dark_ctx = ThemeEvalContext {
        dark: true,
        ..light_ctx
    };

    assert_eq!(
        compiled.prop("panel", KnownProp::Background, false),
        Some(&StyleValue::Color(Rgba8::rgb(255, 255, 255)))
    );
    assert_eq!(
        compiled.prop("panel", KnownProp::Background, true),
        Some(&StyleValue::Color(Rgba8::rgb(23, 23, 23)))
    );
    assert_eq!(
        compiled.resolve_points("panel", KnownProp::Width, &light_ctx),
        Some(576.0)
    );

    let computed_light = compiled.compute(&light_ctx);
    assert_eq!(
        computed_light.points("panel", KnownProp::Width),
        Some(576.0)
    );
    assert_eq!(
        computed_light.points("panel", KnownProp::FontSize),
        Some(24.0)
    );
    assert_eq!(
        computed_light.prop("panel", KnownProp::Background),
        Some(&StyleValue::Color(Rgba8::rgb(255, 255, 255)))
    );

    let computed_dark = compiled.compute(&dark_ctx);
    assert_eq!(
        computed_dark.prop("panel", KnownProp::Background),
        Some(&StyleValue::Color(Rgba8::rgb(23, 23, 23)))
    );
}

#[test]
fn generated_theme_attaches_and_returns_compiled_native_theme() {
    // Direct construction of CompiledProp works in const/static contexts.
    const PROP: CompiledProp = CompiledProp {
        key: PropKey::Known(KnownProp::Padding),
        values: StyleValuePair::new(StyleValue::Points(16.0), StyleValue::Points(16.0)),
    };
    let custom = CompiledNativeTheme::empty();
    let theme = GeneratedTheme::from_static("", &[]).with_compiled_native_theme(custom.clone());
    assert_eq!(theme.compiled_native_theme(), custom);
    assert_eq!(PROP.values.get(false), &StyleValue::Points(16.0));
}
