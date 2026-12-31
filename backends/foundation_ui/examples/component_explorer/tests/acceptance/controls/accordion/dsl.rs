//! Compare the example with the independent Kit text and measurements.

use super::protocol::{Panel, Rect};

pub(super) const ROWS: [&str; 7] = [
    "accessible",
    "content",
    "animated",
    "disabled-item",
    "account",
    "privacy",
    "help",
];
const TITLES: [&str; 7] = [
    "Is it accessible?",
    "Can it hold any content?",
    "Is it animated?",
    "Disabled item",
    "Account Settings",
    "Privacy & Security",
    "Help & Support",
];
const ANSWERS:[&str;7]=[
"Yes. Each item is a button with an aria-expanded state, so screen readers announce whether the section is open, and the whole group can be reached with the keyboard.",
"An item takes any element as its content, not just text. The height animation measures whatever you put in it.",
"Yes. Expanding and collapsing animates the height of the content, and the chevron rotates to follow. Items below move along with it.",
"This item cannot be expanded.",
"Manage your account preferences, security settings, and personal information. You can also configure two-factor authentication here.",
"Control who can see your profile and how your data is used.",
"Browse the documentation, or get in touch with the support team.",
];
pub(super) const SIZES: [&str; 4] = ["XSmall", "Small", "Medium", "Large"];
pub(super) const OPTIONS: [&str; 4] = ["Multiple", "Icons", "Disabled", "Bordered"];
pub(super) const INITIAL: &[&str] = &["accessible", "account"];

pub(super) struct Steps<D>(pub D);

impl<D: Panel> Steps<D> {
    pub async fn rect(&mut self, id: &str) -> Rect {
        let b = self
            .0
            .bounds(id)
            .await
            .unwrap_or_else(|| panic!("Find {id}"));
        if self.0.enforces_desktop_px() {
            assert!(
                b.width > 0.
                    && b.height > 0.
                    && b.x >= 0.
                    && b.y >= 0.
                    && b.x + b.width <= 1141.
                    && b.y + b.height <= 1399.,
                "Show {id} inside the window {b:?}"
            );
        } else {
            assert!(
                b.width > 0. && b.height > 0. && b.x >= 0. && b.y >= 0.,
                "Show {id} inside the viewport {b:?}"
            );
        }
        b
    }

    pub async fn reads(&mut self, id: &str, label: &str) -> Rect {
        assert_eq!(self.0.text(id).await.as_deref(), Some(label), "{id}");
        self.rect(id).await
    }

    pub async fn click(&mut self, row: &str) {
        self.0.click(&format!("accordion-{row}")).await;
    }

    pub async fn option(&mut self, option: &str) {
        self.click("options").await;
        let id = format!("accordion-option-{option}");
        let before = self.0.selected(&id).await.expect("Read option");
        self.0.click(&id).await;
        self.click("options").await;
        self.choice(&id, !before).await;
        self.0.key("escape").await;
    }

    async fn choice(&mut self, id: &str, selected: bool) {
        assert_eq!(self.0.selected(id).await, Some(selected), "{id}");
        let check = format!("{id}-check");
        if selected {
            let glyph = self.reads(&check, "✓").await;
            let label = self.rect(&format!("{id}-label")).await;
            let row = self.rect(id).await;
            assert!(glyph.x >= label.x + label.width);
            assert!(glyph.x + glyph.width <= row.x + row.width);
            assert!(glyph.y >= row.y && glyph.y + glyph.height <= row.y + row.height);
        } else {
            assert_eq!(self.0.bounds(&check).await, None, "Hide the mark on {id}");
        }
    }

    pub async fn menu(&mut self, prefix: &str, labels: [&str; 4], chosen: Option<usize>) {
        let mut bottom = 0.;
        for (i, label) in labels.iter().enumerate() {
            let id = format!("accordion-{prefix}-{}", label.to_lowercase());
            let row = self.rect(&id).await;
            let text = self.reads(&format!("{id}-label"), label).await;
            assert!(text.y >= row.y && text.y + text.height <= row.y + row.height);
            assert!(row.y >= bottom);
            bottom = row.y + row.height;
            self.choice(&id, chosen == Some(i)).await;
        }
    }

    pub async fn answers(&mut self, open: &[&str], disabled: bool) {
        let mut bottom = 0.;
        for (i, row) in ROWS.into_iter().enumerate() {
            let id = format!("accordion-{row}");
            let header = self.rect(&id).await;
            if self.0.enforces_desktop_px() {
                assert!(header.y >= bottom, "Order {row}");
            }
            bottom = header.y + header.height;
            let title = self.reads(&format!("{id}-title"), TITLES[i]).await;
            if self.0.enforces_desktop_px() {
                assert!(title.y >= header.y && title.y + title.height <= bottom);
            }
            let expanded = open.contains(&row);
            if self.0.supports_expanded_attr() {
                assert_eq!(self.0.expanded(&id).await, Some(expanded), "{row}");
            }
            let arrow = format!("{id}-chevron");
            if disabled || row == "disabled-item" {
                if self.0.supports_image_names() {
                    assert_eq!(self.0.bounds(&arrow).await, None);
                }
                assert!(!self.0.focus(&id).await);
            } else if self.0.supports_image_names() {
                assert_eq!(
                    self.0.image(&arrow).await.as_deref(),
                    Some(if expanded {
                        "chevron-up"
                    } else {
                        "chevron-down"
                    })
                );
                let icon = self.rect(&arrow).await;
                assert!(
                    icon.x >= title.x + title.width
                        && icon.x + icon.width <= header.x + header.width
                );
            }
            let body = format!("{id}-answer");
            if expanded {
                let answer = self.reads(&body, ANSWERS[i]).await;
                if self.0.enforces_desktop_px() {
                    assert!(answer.y >= bottom);
                    if i >= 4 {
                        assert!((answer.x - title.x).abs() <= 1.);
                    }
                }
                bottom = answer.y + answer.height;
            } else {
                assert_eq!(self.0.text(&body).await, None, "Hide {row}");
                assert_eq!(self.0.bounds(&body).await, None);
            }
        }
        for (name, label) in [
            ("accordion-switch", "Switch"),
            ("accordion-checkbox", "Or a Checkbox"),
        ] {
            if open.contains(&"content") {
                if self.0.enforces_desktop_px() {
                    self.reads(name, label).await;
                } else {
                    let _ = label;
                    self.rect(name).await;
                }
                assert!(
                    self.0.checked(name).await.is_some(),
                    "Expose checked state on {name}"
                );
            } else {
                assert_eq!(self.0.bounds(name).await, None);
            }
        }
    }

    pub async fn icons(&mut self, enabled: bool) {
        if self.0.supports_image_names() {
            for (i, icon) in ["info", "inbox", "moon", "", "settings", "eye", "info"]
                .into_iter()
                .enumerate()
            {
                let id = format!("accordion-{}", ROWS[i]);
                let name = format!("{id}-icon");
                if i == 3 || (i < 3 && !enabled) {
                    assert_eq!(self.0.bounds(&name).await, None);
                    assert_eq!(self.0.image(&name).await, None);
                    continue;
                }
                assert_eq!(self.0.image(&name).await.as_deref(), Some(icon));
                let image = self.rect(&name).await;
                let title = self.rect(&format!("{id}-title")).await;
                assert!(image.x + image.width <= title.x);
                if i >= 4 {
                    let icon_frame = self.rect(&format!("{id}-tile")).await;
                    assert_eq!((icon_frame.width, icon_frame.height), (32., 32.));
                    assert_eq!(title.x - icon_frame.x, 40.);
                    assert!((image.x + image.width / 2. - icon_frame.x - 16.).abs() <= 1.);
                    assert!((image.y + image.height / 2. - icon_frame.y - 16.).abs() <= 1.);
                }
            }
        }
        let title = self.rect("accordion-account-title").await;
        let tag = self.reads("accordion-new", "New").await;
        if self.0.enforces_desktop_px() {
            assert!(
                (tag.x - title.x - title.width - 8.).abs() <= 1.
                    && tag.y < title.y + title.height
                    && tag.y + tag.height > title.y
            );
        } else {
            assert!(tag.x >= title.x + title.width);
        }
        if self.0.supports_paint_inspection() {
            assert!(self.0.outlined("accordion-new").await);
        }
    }

    pub async fn size(&mut self, index: usize) {
        let custom = self.rect("accordion-account").await;
        self.reads("accordion-size", "Size: Medium").await;
        let first = self.rect("accordion-accessible").await;
        self.click("size").await;
        self.menu("size", SIZES, Some(2)).await;
        if self.0.enforces_desktop_px() {
            assert_eq!(self.rect("accordion-accessible").await, first);
        }
        self.click(&format!("size-{}", SIZES[index].to_lowercase()))
            .await;
        self.reads("accordion-size", &format!("Size: {}", SIZES[index]))
            .await;
        if self.0.enforces_desktop_px() {
            let header = self.rect("accordion-accessible").await;
            let title = self.rect("accordion-accessible-title").await;
            assert_eq!(title.x - header.x, [6., 8., 12., 16.][index]);
            let after = self.rect("accordion-account").await;
            assert_eq!((custom.width, custom.height), (after.width, after.height));
        }
        self.answers(INITIAL, false).await;
        self.click("size").await;
        self.menu("size", SIZES, Some(index)).await;
    }
}
