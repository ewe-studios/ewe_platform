//! Compare the five sections at the standard 16 pixel root font size.

use super::protocol::{Gallery, Item, TagReader};

const STATUS: [&str; 7] = [
    "Tag",
    "Secondary",
    "Danger",
    "Success",
    "Warning",
    "Info",
    "Custom",
];
const COLORS: [&str; 18] = [
    "Neutral", "Red", "Orange", "Amber", "Yellow", "Lime", "Green", "Emerald", "Teal", "Cyan",
    "Sky", "Blue", "Indigo", "Violet", "Purple", "Fuchsia", "Pink", "Rose",
];

pub(super) struct TagDsl<'a, D> {
    reader: &'a mut D,
}

fn labels(items: &[Item]) -> Vec<&str> {
    items.iter().map(|i| i.label.as_str()).collect()
}

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1.0,
        "Expected {expected} within one pixel, got {actual}"
    );
}

fn check_group(items: &[Item], heading: &Item, colors: bool, height: f64) {
    let first = &items[0];
    assert!(first.y >= heading.y + heading.height);
    for item in items {
        assert!(item.width > 0.0 && item.x >= heading.x, "{item:?}");
        close(item.height, height);
        if colors {
            assert!(
                item.x + item.width <= first.x + 641.0,
                "Color exceeds 640 pixels"
            );
        }
    }
    for pair in items.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        if colors && b.y > a.y + 1.0 {
            close(b.y - a.y - a.height, 8.0);
            close(b.x, first.x);
            assert!(
                a.x + a.width + 8.0 + b.width > first.x + 639.0,
                "Premature wrap"
            );
        } else {
            close(b.y, a.y);
            close(b.x - a.x - a.width, 8.0);
        }
    }
}

impl<'a, D: TagReader> TagDsl<'a, D> {
    pub(super) fn new(reader: &'a mut D) -> Self {
        Self { reader }
    }

    pub(super) async fn open(&mut self) -> Gallery {
        let page = self.reader.open_tags().await;
        Self::check(&page, "Medium");
        page
    }

    pub(super) fn check(page: &Gallery, size: &str) {
        assert_eq!(
            page.description.label,
            "A short item that can be used to categorize or label content."
        );
        assert_eq!(page.size.label, format!("Size: {size}"));
        assert_eq!(page.actions, ["tag-size"]);
        assert!(page.icons.is_empty(), "{:?}", page.icons);
        assert_eq!(
            labels(&page.headings),
            ["Default", "Outline", "Rounded", "Square", "Colors"]
        );
        let height = match size {
            "Medium" => 25.0,
            "Large" => 27.5,
            "Small" | "XSmall" => 20.0,
            _ => panic!("Unknown size"),
        };
        assert!(page.size.y >= page.description.y + page.description.height);
        let mut bottom = page.size.y + page.size.height;
        let mut centers = Vec::new();
        for (index, (heading, items)) in page.headings.iter().zip(&page.groups).enumerate() {
            let expected = match index {
                0 | 1 => &STATUS[..],
                2 | 3 => &STATUS[..6],
                _ => &COLORS[..],
            };
            assert_eq!(labels(items), expected, "{}", heading.label);
            assert!(heading.y >= bottom, "{}", heading.label);
            close(heading.x, page.headings[0].x);
            check_group(items, heading, index == 4, height);
            let last = items.last().unwrap();
            bottom = last.y + last.height;
            if index < 4 {
                centers.push((items[0].x + last.x + last.width) / 2.0);
            }
        }
        for x in &centers {
            close(*x, centers[0]);
        }
        // The toolbar ends at the right frame edge. Colors centers its 640 pixel block.
        close(
            (page.headings[0].x + page.size.x + page.size.width) / 2.0,
            centers[0],
        );
        close(page.groups[4][0].x + 320.0, centers[0]);
        if size == "Medium" {
            for rows in page.groups.windows(2) {
                close(rows[1][0].y - rows[0][0].y, 127.0);
            }
            // Allow up to four pixels for platform font metric differences on auto-sized labels.
            for (tag, width) in page.groups[0]
                .iter()
                .zip([43., 83., 64., 70., 69., 44., 66.])
            {
                assert!(
                    (tag.width - width).abs() <= 4.0,
                    "Expected {width} within four pixels for {}, got {}",
                    tag.label,
                    tag.width
                );
            }
        }
        for row in &page.groups[1..4] {
            for (a, b) in page.groups[0].iter().zip(row) {
                close(a.width, b.width);
            }
        }
    }

    pub(super) async fn choose(&mut self, before: &Gallery, size: &str) -> Gallery {
        assert_eq!(
            self.reader.size_menu().await,
            ["XSmall", "Small", "Medium", "Large"]
        );
        let after = self.reader.choose(size, &before.size.label).await;
        Self::check(&after, size);
        after
    }

    pub(super) fn same_layout(first: &Gallery, second: &Gallery) {
        for (a, b) in first
            .groups
            .iter()
            .flatten()
            .zip(second.groups.iter().flatten())
        {
            assert_eq!(
                (&a.label, a.x, a.y, a.width, a.height),
                (&b.label, b.x, b.y, b.width, b.height)
            );
        }
    }

    pub(super) fn matching_edges(first: &Item, second: &Item) {
        let a = first.edge.expect("Read the first status edge");
        let b = second.edge.expect("Read the matching status edge");
        assert!(
            a.into_iter()
                .zip(b)
                .all(|(left, right)| left.abs_diff(right) <= 10),
            "Different edge colors for {first:?} and {second:?}"
        );
    }

    pub(super) fn smaller(small: &Gallery, large: &Gallery) {
        for (a, b) in small
            .groups
            .iter()
            .flatten()
            .zip(large.groups.iter().flatten())
        {
            assert!(
                a.width < b.width && a.height < b.height,
                "{a:?} versus {b:?}"
            );
        }
    }
}
