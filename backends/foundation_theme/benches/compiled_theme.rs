//! Criterion benchmarks for compiled native theme parsing, lookup, and evaluation.

use std::borrow::Cow;
use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use foundation_theme::compiled::{
    CalcOp, CompiledNativeTheme, KnownProp, StyleValue, ThemeEvalContext,
};

const SAMPLE_THEME_JSON: &str = r##"{
  "surface-card": {
    "background-color": ["#ffffff", "#18181b"],
    "border-color": ["#e4e4e7", "#27272a"],
    "border-width": ["1px", "1px"],
    "border-radius": ["12px", "12px"],
    "padding": ["16px", "16px"],
    "color": ["#09090b", "#fafafa"]
  },
  "btn-primary": {
    "background-color": ["#2563eb", "#3b82f6"],
    "hover-background": ["#1d4ed8", "#60a5fa"],
    "active-background": ["#1e40af", "#2563eb"],
    "color": ["#ffffff", "#09090b"],
    "border-radius": ["8px", "8px"],
    "font-size": ["0.875rem", "0.875rem"],
    "font-weight": ["600", "600"],
    "height": ["36px", "36px"]
  },
  "btn-secondary": {
    "background-color": ["#f4f4f5", "#27272a"],
    "hover-background": ["#e4e4e7", "#3f3f46"],
    "color": ["#18181b", "#fafafa"],
    "border-radius": ["8px", "8px"],
    "font-size": ["0.875rem", "0.875rem"],
    "height": ["36px", "36px"]
  },
  "input-field": {
    "background-color": ["#ffffff", "#09090b"],
    "border-color": ["#d4d4d8", "#3f3f46"],
    "border-width": ["1px", "1px"],
    "border-radius": ["6px", "6px"],
    "color": ["#09090b", "#fafafa"],
    "caret-color": ["#2563eb", "#60a5fa"],
    "height": ["36px", "36px"],
    "width": ["calc(100% - 16px)", "calc(100% - 16px)"]
  },
  "badge-accent": {
    "background-color": ["#dbeafe", "#1e3a8a"],
    "color": ["#1d4ed8", "#bfdbfe"],
    "border-radius": ["9999px", "9999px"],
    "font-size": ["0.75rem", "0.75rem"]
  },
  "panel-shell": {
    "background-color": ["#fafafa", "#09090b"],
    "width": ["clamp(240px, 30vw, 420px)", "clamp(240px, 30vw, 420px)"],
    "height": ["100vh", "100vh"],
    "gap": ["12px", "12px"],
    "display": ["flex", "flex"],
    "flex-direction": ["column", "column"]
  },
  "text-heading": {
    "color": ["#09090b", "#fafafa"],
    "font-size": ["1.5rem", "1.5rem"],
    "font-weight": ["700", "700"]
  },
  "text-muted": {
    "color": ["#71717a", "#a1a1aa"],
    "font-size": ["0.875rem", "0.875rem"]
  }
}"##;

fn bench_from_json(c: &mut Criterion) {
    c.bench_function("compiled_theme_from_json", |b| {
        b.iter(|| {
            CompiledNativeTheme::from_json(black_box(SAMPLE_THEME_JSON))
                .expect("Parse sample theme JSON")
        });
    });
}

fn bench_lookup_owned(c: &mut Criterion) {
    let theme = CompiledNativeTheme::from_json(SAMPLE_THEME_JSON).expect("Parse sample theme JSON");

    c.bench_function("compiled_theme_class_hit", |b| {
        b.iter(|| theme.class(black_box("btn-primary")));
    });

    c.bench_function("compiled_theme_class_miss", |b| {
        b.iter(|| theme.class(black_box("missing-utility-class")));
    });

    c.bench_function("compiled_theme_prop_hit", |b| {
        b.iter(|| {
            theme.prop(
                black_box("btn-primary"),
                black_box(KnownProp::BackgroundColor),
                black_box(true),
            )
        });
    });
}

fn bench_calc_resolve(c: &mut Criterion) {
    let ctx = ThemeEvalContext {
        dark: false,
        root_font_size: 16.0,
        parent_font_size: 14.0,
        viewport_width: 1280.0,
        viewport_height: 800.0,
        container_size: 640.0,
    };

    // Represents `calc(100% - 16px)`.
    let calc_sub = StyleValue::Calc(Cow::Borrowed(&[
        CalcOp::PushPercent(100.0),
        CalcOp::PushPoints(16.0),
        CalcOp::Sub,
    ]));

    // Represents `clamp(240px, 30vw, 420px)`.
    let calc_clamp = StyleValue::Calc(Cow::Borrowed(&[
        CalcOp::PushPoints(240.0),
        CalcOp::PushVw(30.0),
        CalcOp::PushPoints(420.0),
        CalcOp::Clamp,
    ]));

    c.bench_function("style_value_resolve_calc_sub", |b| {
        b.iter(|| black_box(&calc_sub).resolve_points(black_box(&ctx)));
    });

    c.bench_function("style_value_resolve_calc_clamp", |b| {
        b.iter(|| black_box(&calc_clamp).resolve_points(black_box(&ctx)));
    });
}

fn bench_compute_theme(c: &mut Criterion) {
    let theme = CompiledNativeTheme::from_json(SAMPLE_THEME_JSON).expect("Parse sample theme JSON");
    let ctx = ThemeEvalContext {
        dark: true,
        root_font_size: 16.0,
        parent_font_size: 14.0,
        viewport_width: 1280.0,
        viewport_height: 800.0,
        container_size: 640.0,
    };

    c.bench_function("compiled_theme_compute", |b| {
        b.iter(|| theme.compute(black_box(&ctx)));
    });
}

criterion_group!(
    compiled_theme_benches,
    bench_from_json,
    bench_lookup_owned,
    bench_calc_resolve,
    bench_compute_theme
);
criterion_main!(compiled_theme_benches);
