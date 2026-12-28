//! Criterion benchmarks for shared font inspection, emoji run splitting, and WOFF checks.

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use foundation_ui::font::{
    for_each_italic_run, is_emoji_presentation, is_woff, measure_with_trailing_whitespace,
    names_woff, split_italic_runs, woff_tables_size,
};

fn sample_woff_header() -> Vec<u8> {
    // Minimal 44-byte WOFF 1.0 header followed by two 20-byte table directory records.
    let mut bytes = vec![0u8; 44 + 40];
    bytes[0..4].copy_from_slice(b"wOFF");
    bytes[12..14].copy_from_slice(&2u16.to_be_bytes());
    // Table 0: compressed 1024 bytes, original 4096 bytes.
    bytes[44 + 8..44 + 12].copy_from_slice(&1024u32.to_be_bytes());
    bytes[44 + 12..44 + 16].copy_from_slice(&4096u32.to_be_bytes());
    // Table 1: compressed 2048 bytes, original 8192 bytes.
    bytes[64 + 8..64 + 12].copy_from_slice(&2048u32.to_be_bytes());
    bytes[64 + 12..64 + 16].copy_from_slice(&8192u32.to_be_bytes());
    bytes
}

fn bench_emoji_and_runs(c: &mut Criterion) {
    let mixed = "Deploy status 🚀 ready for review ✨ with zero warnings ✅";
    let ascii = "Plain ASCII status line with no emoji clusters";

    c.bench_function("font_is_emoji_presentation", |b| {
        b.iter(|| {
            (
                is_emoji_presentation(black_box("A")),
                is_emoji_presentation(black_box("🚀")),
                is_emoji_presentation(black_box("👩\u{200D}💻")),
                is_emoji_presentation(black_box("✈\u{FE0E}")),
            )
        });
    });

    c.bench_function("font_for_each_italic_run_mixed", |b| {
        b.iter(|| {
            let mut count = 0usize;
            for_each_italic_run(black_box(mixed), true, |run| {
                black_box(run);
                count += 1;
            });
            count
        });
    });

    c.bench_function("font_split_italic_runs_mixed", |b| {
        b.iter(|| split_italic_runs(black_box(mixed), true));
    });

    c.bench_function("font_for_each_italic_run_ascii", |b| {
        b.iter(|| {
            let mut count = 0usize;
            for_each_italic_run(black_box(ascii), true, |run| {
                black_box(run);
                count += 1;
            });
            count
        });
    });

    c.bench_function("font_measure_trailing_whitespace", |b| {
        b.iter(|| {
            measure_with_trailing_whitespace(black_box("Hello world   "), |text| {
                #[allow(clippy::cast_precision_loss)]
                {
                    text.len() as f32 * 8.0
                }
            })
        });
    });
}

fn bench_woff_validation(c: &mut Criterion) {
    let header = sample_woff_header();

    c.bench_function("font_woff_header_validation", |b| {
        b.iter(|| {
            let data = black_box(header.as_slice());
            (
                is_woff(data),
                names_woff(black_box("/assets/inter.woff2?v=1")),
                woff_tables_size(data),
            )
        });
    });
}

criterion_group!(
    font_pipeline_benches,
    bench_emoji_and_runs,
    bench_woff_validation
);
criterion_main!(font_pipeline_benches);
