//! Criterion benchmarks for shared no-std user interface rules.

use std::hint::black_box;
use std::num::{NonZeroU32, NonZeroUsize};
use std::str::FromStr;

use criterion::{Criterion, criterion_group, criterion_main};
use foundation_ui::shared::{
    input_format::{InputFormat, InputPurpose},
    layout::{DOCK_PANEL_DRAG_CLASS, SPLITTER_TARGET_PREFIX},
    phone_mask::PhoneMask,
    plot::LinearScale,
    rows::{Rows, VirtualListViewport},
    slider::{SliderKey, SliderRange},
};

fn bench_rows(c: &mut Criterion) {
    let items: Vec<u32> = (0..500).collect();
    let page_size = NonZeroUsize::new(25).expect("Non-zero page size");

    c.bench_function("shared_rows_visible_and_select", |b| {
        b.iter(|| {
            let mut rows = Rows::new(page_size);
            let visible = rows.visible(black_box(&items));
            let target = visible[visible.len() / 2];
            rows.select(black_box(&items), black_box(target))
        });
    });

    c.bench_function("shared_virtual_viewport_parse", |b| {
        b.iter(|| VirtualListViewport::from_str(black_box("120:160")));
    });
}

fn bench_plot_scale(c: &mut Criterion) {
    let scale = LinearScale::new(0.0, 1000.0).expect("Valid linear scale");
    let samples = [0.0, 125.5, 250.0, 499.9, 750.25, 999.0, 1200.0];

    c.bench_function("shared_plot_linear_scale", |b| {
        b.iter(|| {
            let mut sum = 0.0_f64;
            for &sample in black_box(&samples) {
                if let Some(fraction) = scale.fraction(sample) {
                    sum += fraction;
                }
            }
            sum
        });
    });
}

fn bench_input_format(c: &mut Criterion) {
    let decimal = InputFormat::Decimal { fraction_digits: 2 };
    let pattern = InputFormat::Pattern("AAA-9999");

    c.bench_function("shared_input_format_decimal", |b| {
        b.iter(|| decimal.display(black_box("1234567.89")));
    });

    c.bench_function("shared_input_format_pattern", |b| {
        b.iter(|| pattern.display(black_box("ABC1234")));
    });

    c.bench_function("shared_input_format_from_classes", |b| {
        b.iter(|| {
            let classes = black_box("field-base input-purpose-email input-decimal-2");
            (
                InputPurpose::from_classes(classes),
                InputFormat::from_classes(classes),
            )
        });
    });

    c.bench_function("shared_phone_mask_format", |b| {
        b.iter(|| PhoneMask::format(black_box("4155550199")));
    });
}

fn bench_slider_and_layout(c: &mut Criterion) {
    let range = SliderRange::new(0, 1000, NonZeroU32::new(5).expect("Non-zero step"))
        .expect("Valid slider range");

    c.bench_function("shared_slider_range_ops", |b| {
        b.iter(|| {
            let snapped = range.snap(black_box(373));
            let frac = range.at_fraction(black_box(0.625));
            let next = range.key_value(snapped, SliderKey::Increase);
            (snapped, frac, next)
        });
    });

    c.bench_function("shared_layout_class_scan", |b| {
        b.iter(|| {
            let classes = black_box("panel-frame dock-panel-drag splitter-pane-main");
            let mut is_drag = false;
            let mut target = None;
            for class in classes.split_ascii_whitespace() {
                if class == DOCK_PANEL_DRAG_CLASS {
                    is_drag = true;
                } else if let Some(name) = class.strip_prefix(SPLITTER_TARGET_PREFIX) {
                    target = Some(name);
                }
            }
            (is_drag, target)
        });
    });
}

criterion_group!(
    shared_rules_benches,
    bench_rows,
    bench_plot_scale,
    bench_input_format,
    bench_slider_and_layout
);
criterion_main!(shared_rules_benches);
