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
    pub fn rect(&self, id: &str) -> Rect {
        let b = self.0.bounds(id).unwrap_or_else(|| panic!("Find {id}"));
        assert!(
            b.width > 0.
                && b.height > 0.
                && b.x >= 0.
                && b.y >= 0.
                && b.x + b.width <= 1141.
                && b.y + b.height <= 1399.,
            "Show {id} inside the window {b:?}"
        );
        b
    }
    pub fn reads(&mut self, id: &str, label: &str) -> Rect {
        assert_eq!(self.0.text(id).as_deref(), Some(label), "{id}");
        self.rect(id)
    }
    pub fn click(&mut self, row: &str) {
        self.0.click(&format!("accordion-{row}"));
    }
    pub fn option(&mut self, option: &str) {
        self.click("options");
        let id = format!("accordion-option-{option}");
        let before = self.0.selected(&id).expect("Read option");
        self.0.click(&id);
        self.click("options");
        self.choice(&id, !before);
        self.0.key("escape");
    }
    fn choice(&mut self, id: &str, selected: bool) {
        assert_eq!(self.0.selected(id), Some(selected), "{id}");
        let check = format!("{id}-check");
        if selected {
            let glyph = self.reads(&check, "✓");
            let label = self.rect(&format!("{id}-label"));
            let row = self.rect(id);
            assert!(glyph.x >= label.x + label.width);
            assert!(glyph.x + glyph.width <= row.x + row.width);
            assert!(glyph.y >= row.y && glyph.y + glyph.height <= row.y + row.height);
        } else {
            assert_eq!(self.0.bounds(&check), None, "Hide the mark on {id}");
        }
    }
    pub fn menu(&mut self, prefix: &str, labels: [&str; 4], chosen: Option<usize>) {
        let mut bottom = 0.;
        for (i, label) in labels.iter().enumerate() {
            let id = format!("accordion-{prefix}-{}", label.to_lowercase());
            let row = self.rect(&id);
            let text = self.reads(&format!("{id}-label"), label);
            assert!(text.y >= row.y && text.y + text.height <= row.y + row.height);
            assert!(row.y >= bottom);
            bottom = row.y + row.height;
            self.choice(&id, chosen == Some(i));
        }
    }
    pub fn answers(&mut self, open: &[&str], disabled: bool) {
        let mut bottom = 0.;
        for (i, row) in ROWS.into_iter().enumerate() {
            let id = format!("accordion-{row}");
            let header = self.rect(&id);
            assert!(header.y >= bottom, "Order {row}");
            bottom = header.y + header.height;
            let title = self.reads(&format!("{id}-title"), TITLES[i]);
            assert!(title.y >= header.y && title.y + title.height <= bottom);
            let expanded = open.contains(&row);
            assert_eq!(self.0.expanded(&id), Some(expanded), "{row}");
            let arrow = format!("{id}-chevron");
            if disabled || row == "disabled-item" {
                assert_eq!(self.0.bounds(&arrow), None);
                assert!(!self.0.focus(&id));
            } else {
                assert_eq!(
                    self.0.image(&arrow).as_deref(),
                    Some(if expanded {
                        "chevron-up"
                    } else {
                        "chevron-down"
                    })
                );
                let icon = self.rect(&arrow);
                assert!(
                    icon.x >= title.x + title.width
                        && icon.x + icon.width <= header.x + header.width
                );
            }
            let body = format!("{id}-answer");
            if expanded {
                let answer = self.reads(&body, ANSWERS[i]);
                assert!(answer.y >= bottom);
                if i >= 4 {
                    assert!((answer.x - title.x).abs() <= 1.);
                }
                bottom = answer.y + answer.height;
            } else {
                assert_eq!(self.0.text(&body), None, "Hide {row}");
                assert_eq!(self.0.bounds(&body), None);
            }
        }
        for (name, label) in [
            ("accordion-switch", "Switch"),
            ("accordion-checkbox", "Or a Checkbox"),
        ] {
            if open.contains(&"content") {
                self.reads(name, label);
                assert!(
                    self.0.checked(name).is_some(),
                    "Expose checked state on {name}"
                );
            } else {
                assert_eq!(self.0.bounds(name), None);
            }
        }
    }
    pub fn icons(&mut self, enabled: bool) {
        for (i, icon) in ["info", "inbox", "moon", "", "settings", "eye", "info"]
            .into_iter()
            .enumerate()
        {
            let id = format!("accordion-{}", ROWS[i]);
            let name = format!("{id}-icon");
            if i == 3 || (i < 3 && !enabled) {
                assert_eq!(self.0.bounds(&name), None);
                assert_eq!(self.0.image(&name), None);
                continue;
            }
            assert_eq!(self.0.image(&name).as_deref(), Some(icon));
            let image = self.rect(&name);
            let title = self.rect(&format!("{id}-title"));
            assert!(image.x + image.width <= title.x);
            if i >= 4 {
                let icon_frame = self.rect(&format!("{id}-tile"));
                assert_eq!((icon_frame.width, icon_frame.height), (32., 32.));
                assert_eq!(title.x - icon_frame.x, 40.);
                assert!((image.x + image.width / 2. - icon_frame.x - 16.).abs() <= 1.);
                assert!((image.y + image.height / 2. - icon_frame.y - 16.).abs() <= 1.);
            }
        }
        let title = self.rect("accordion-account-title");
        let tag = self.reads("accordion-new", "New");
        assert!(
            (tag.x - title.x - title.width - 8.).abs() <= 1.
                && tag.y < title.y + title.height
                && tag.y + tag.height > title.y
        );
        assert!(self.0.outlined("accordion-new"));
    }
    pub fn size(&mut self, index: usize) {
        let custom = self.rect("accordion-account");
        self.reads("accordion-size", "Size: Medium");
        let first = self.rect("accordion-accessible");
        self.click("size");
        self.menu("size", SIZES, Some(2));
        assert_eq!(self.rect("accordion-accessible"), first);
        self.click(&format!("size-{}", SIZES[index].to_lowercase()));
        self.reads("accordion-size", &format!("Size: {}", SIZES[index]));
        let header = self.rect("accordion-accessible");
        let title = self.rect("accordion-accessible-title");
        assert_eq!(title.x - header.x, [6., 8., 12., 16.][index]);
        let after = self.rect("accordion-account");
        assert_eq!((custom.width, custom.height), (after.width, after.height));
        self.answers(INITIAL, false);
        self.click("size");
        self.menu("size", SIZES, Some(index));
    }
}
