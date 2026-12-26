//! Criterion benchmarks for desktop style application and headless frame redraws.

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use foundation_theme::compiled::{CompiledNativeTheme, KnownProp};
use foundation_ui::components::{Button, TextInput};
use foundation_ui_native::{
    NativeCore, NativePlatform,
    desktop::{
        DesktopView, GeneratedTheme, HeadlessDesktop, px, size,
        style::{Viewport, apply, color, points},
    },
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{RenderPlatform, ViewIds, index_content},
};
use foundation_ui_wire::{OwnedFrame, WireLimits};

const SAMPLE_THEME_JSON: &str = r##"{
  "bench-card": {
    "background-color": ["#ffffff", "#18181b"],
    "border-color": ["#e4e4e7", "#27272a"],
    "border-width": ["1px", "1px"],
    "border-radius": ["10px", "10px"],
    "padding": ["16px", "16px"],
    "color": ["#09090b", "#fafafa"]
  },
  "bench-input": {
    "background-color": ["#ffffff", "#09090b"],
    "border-color": ["#d4d4d8", "#3f3f46"],
    "border-width": ["1px", "1px"],
    "border-radius": ["6px", "6px"],
    "height": ["36px", "36px"],
    "color": ["#09090b", "#fafafa"]
  },
  "bench-btn": {
    "background-color": ["#2563eb", "#3b82f6"],
    "color": ["#ffffff", "#09090b"],
    "border-radius": ["8px", "8px"],
    "height": ["36px", "36px"]
  }
}"##;

struct BenchFixture;

#[foundation_ui_runtime::view_defaults(name = "desktop_render_bench_fixture")]
impl RenderPlatform for BenchFixture {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        let search = TextInput::new("bench-search", "Search")
            .with_placeholder("Filter items")
            .with_utility_classes("bench-input")
            .render("");
        let action = Button::new("bench-action", "Apply", "host:desktop_render_bench_fixture")
            .with_utility_classes("bench-btn")
            .render(true);
        index_content(
            ctx,
            html! {
                <Stack id="bench-root" class="bench-card" padding="16" spacing="12">
                    <Text id="bench-title">Desktop render benchmark</Text>
                    {search}
                    {action}
                </Stack>
            },
        )
        .await
    }
}

fn build_view() -> DesktopView {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    let mut actions = ActionRegistry::new();
    actions
        .register(BenchFixture)
        .expect("Register benchmark fixture");
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let bytes = foundation_core::valtron::block_on_future_scoped(core.open_index::<BenchFixture>())
        .expect("Open benchmark fixture");
    let limits = WireLimits::default();
    let frame = OwnedFrame::new(bytes, &limits).expect("Verify benchmark frame");
    DesktopView::from_frame(&frame, &limits).expect("Mount benchmark view")
}

fn bench_desktop_style(c: &mut Criterion) {
    let view = build_view();
    let node = view.root();
    let theme =
        CompiledNativeTheme::from_json(SAMPLE_THEME_JSON).expect("Parse benchmark theme JSON");
    let viewport = Viewport::new(1280.0, 800.0, false);

    c.bench_function("desktop_style_color_lookup", |b| {
        b.iter(|| {
            color(
                black_box(node),
                black_box(&theme),
                black_box(KnownProp::BackgroundColor),
                black_box(false),
            )
        });
    });

    c.bench_function("desktop_style_points_lookup", |b| {
        b.iter(|| {
            points(
                black_box(node),
                black_box(&theme),
                black_box(KnownProp::BorderRadius),
                black_box(false),
            )
        });
    });

    c.bench_function("desktop_style_apply", |b| {
        b.iter(|| {
            apply(
                gpui::div(),
                black_box(node),
                black_box(&theme),
                black_box(viewport),
            )
        });
    });
}

fn bench_headless_redraw(c: &mut Criterion) {
    let view = build_view();
    let theme = GeneratedTheme::from_static("", &[])
        .with_native_manifest(SAMPLE_THEME_JSON)
        .expect("Parse generated theme");
    let mut host = HeadlessDesktop::open_with_theme(view, None, size(px(1280.0), px(800.0)), theme);

    c.bench_function("headless_desktop_redraw", |b| {
        b.iter(|| {
            host.redraw();
        });
    });
}

criterion_group!(
    desktop_render_benches,
    bench_desktop_style,
    bench_headless_redraw
);
criterion_main!(desktop_render_benches);
