//! Compare the captured menu sequence, symbols, clipping and disabled state.
use super::{
    checks::{labels, root, row},
    Steps,
};
use crate::menu::protocol::Panel;
fn short(panel: &Panel) {
    assert_eq!(
        labels(panel),
        [
            "Total 100 items",
            "Item 0",
            "Item 1",
            "Item 2",
            "Item 3",
            "Item 4"
        ]
    );
    assert!(panel.rows.iter().all(|r| r.visible && r.arrow.is_empty()));
}
impl<D> Steps<D> {
    pub(in crate::menu) fn then_edit_rows(&self) {
        let p = root(&self.now);
        assert!(p.width >= 250.);
        assert_eq!(
            labels(p),
            [
                "About",
                "|",
                "Handle Click",
                "|",
                "Copy",
                "Cut",
                "Paste",
                "|",
                "Check Side None",
                "|",
                "Search",
                "Search (medium icon)",
                "|",
                "Custom Element",
                "Custom Element",
                "Custom",
                "|",
                "Disabled Item",
                "|",
                "Links",
                "|",
                "Other Links"
            ]
        );
        for label in ["Handle Click", "Copy", "Cut", "Paste"] {
            assert_eq!(row(p, label).icon, "");
        }
        let small = row(p, "Search");
        let big = row(p, "Search (medium icon)");
        assert_eq!(small.icon, "button-search.svg");
        assert_eq!(big.icon, small.icon);
        assert!(big.size > small.size && small.size > 0.);
        assert_eq!(p.rows[13].detail, "This is sub-title");
        assert!(p.rows[13].detail_below);
        assert_eq!(p.rows[14].detail, "checked");
        assert!(!p.rows[14].detail_below);
        assert_eq!(p.rows[15].detail, "element");
        assert_eq!(p.rows[15].icon, "info.svg");
        assert!(!row(p, "Disabled Item").enabled);
    }
    pub(in crate::menu) fn then_destinations(&self) {
        assert_eq!(
            self.now.links,
            [
                "GPUI Component",
                "GPUI Kit",
                "Zed",
                "Crates",
                "Rust Docs",
                "Docs.rs",
                "GPUI Kit"
            ]
        );
        assert_eq!(
            self.now.destinations,
            [
                "https://github.com/longbridge/gpui-kit",
                "https://gpui-kit.com",
                "https://zed.dev",
                "https://crates.io",
                "https://docs.rs",
                "https://docs.rs",
                "https://gpui-kit.com"
            ]
        );
    }
    pub(in crate::menu) fn then_actions(&self) {
        let p = root(&self.now);
        assert!(p.width >= 220.);
        assert_eq!(
            labels(p),
            [
                "Copy",
                "Search",
                "Rename",
                "|",
                "Close",
                "Delete",
                "Delete Permanently"
            ]
        );
        for (name, icon) in [
            ("Copy", "copy.svg"),
            ("Search", "button-search.svg"),
            ("Rename", ""),
            ("Close", "close.svg"),
            ("Delete", "delete.svg"),
            ("Delete Permanently", "delete.svg"),
        ] {
            assert_eq!(row(p, name).icon, icon);
        }
        let close = row(p, "Close");
        let disabled = row(p, "Delete Permanently");
        assert!(close.enabled && row(p, "Delete").enabled && !disabled.enabled);
        assert_eq!(close.color.as_deref(), Some("#dc2626"));
        assert_eq!(disabled.color.as_deref(), Some("#737373"));
        assert_eq!(close.color, row(p, "Delete").color);
        assert_ne!(close.color, row(p, "Rename").color);
        assert_ne!(close.color, disabled.color);
    }
    pub(in crate::menu) fn then_context(&self) {
        assert_eq!(
            labels(root(&self.now)),
            [
                "About",
                "|",
                "Cut",
                "Copy",
                "Paste",
                "|",
                "This is a label",
                "Check Side None",
                "|",
                "Settings",
                "|",
                "Search All"
            ]
        );
    }
    pub(in crate::menu) fn then_settings(&self) {
        assert_eq!(
            labels(&self.now.panels[1]),
            ["Info 0", "|", "Item 1", "Item 2", "|", "More"]
        );
        assert!(row(root(&self.now), "Search All").visible);
    }
    pub(in crate::menu) fn then_more(&self) {
        assert_eq!(
            labels(&self.now.panels[2]),
            ["More Item 1", "More Item 2", "|", "Even More"]
        );
    }
    pub(in crate::menu) fn then_deeper(&self) {
        let p = &self.now.panels[3];
        assert_eq!(labels(p), ["Deep Item 1", "Deep Item 2", "|", "Deepest"]);
        assert_eq!(row(p, "Deepest").arrow, "chevron-right.svg");
    }
    pub(in crate::menu) fn then_leaves(&self) {
        let p = &self.now.panels[4];
        assert_eq!(labels(p), ["Leaf 1", "Leaf 2"]);
        assert!(p.rows.iter().all(|r| r.visible));
    }
    pub(in crate::menu) fn then_short_context(&self) {
        let p = root(&self.now);
        assert_eq!(labels(p), ["About", "|", "Item 1"]);
        assert_eq!(row(p, "About").external, "external-link.svg");
    }
    pub(in crate::menu) fn then_internal(&self) {
        assert_eq!(row(root(&self.now), "About").external, "");
    }
    pub(in crate::menu) fn then_long(&self) {
        let p = root(&self.now);
        assert!(
            p.height <= 300. && p.width >= 100.,
            "Actual menu {} × {}",
            p.width,
            p.height
        );
        assert_eq!(p.rows[0].name, "Total 100 items");
        assert!(row(p, "Item 0").visible && !row(p, "More 99").visible);
    }
    pub(in crate::menu) fn then_compact(&self) {
        let p = root(&self.now);
        short(p);
        assert!(p.height < 300. && p.width >= 100.);
    }
    pub(in crate::menu) fn then_last(&self) {
        let p = root(&self.now);
        let mut expected = vec!["Total 100 items".to_owned()];
        for n in 0..100 {
            if n % 5 == 0 {
                expected.push("|".to_owned());
            }
            if n % 10 == 9 {
                let label = format!("More {n}");
                assert_eq!(row(p, &label).arrow, "chevron-right.svg");
                expected.push(label);
            } else {
                expected.push(format!("Item {n}"));
            }
        }
        assert_eq!(labels(p), expected);
        let track = &self.now.motion;
        assert_eq!(track.len(), 5);
        let after_entry = track[1].actions + 1;
        assert_eq!(track[2].actions, after_entry, "first hover {track:?}");
        assert_eq!(track[3].actions, after_entry, "stationary redraw {track:?}");
        assert_eq!(
            track[4].actions, after_entry,
            "motion within More 99 {track:?}"
        );
        assert_ne!(track[0].offset, track[1].offset, "{track:?}");
        for step in &track[1..] {
            assert!(
                step.row[0] >= step.view[0] && step.row[1] <= step.view[1],
                "{track:?}"
            );
        }
        assert!(
            !row(p, "Item 0").visible && row(p, "More 99").visible,
            "{track:?}"
        );
        let child = &self.now.panels[1];
        let trigger = row(p, "More 99");
        assert!(
            (child.top..=child.top + child.height).contains(&trigger.middle),
            "More 99 center {} outside branch {}..{}",
            trigger.middle,
            child.top,
            child.top + child.height
        );
        assert!(
            (child.left - trigger.right).abs() <= 12.,
            "More 99 edge {}, branch {}",
            trigger.right,
            child.left
        );
        assert_eq!(labels(child), ["Item 99 copy", "Item 99 duplicate"]);
        assert!(child.rows.iter().all(|r| r.visible));
    }
    pub(in crate::menu) fn then_five(&self) {
        short(root(&self.now));
    }
}
