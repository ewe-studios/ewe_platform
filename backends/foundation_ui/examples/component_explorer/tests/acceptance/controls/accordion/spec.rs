//! Follow the gallery cases in story 52.

use super::{
    dsl::{Steps, INITIAL, OPTIONS},
    protocol::Panel,
};

impl<D: Panel> Steps<D> {
    pub fn new_tag_outline(&mut self) {
        self.reads("accordion-new", "New");
        assert_eq!(
            self.0.outline_color("accordion-new"),
            Some([116, 197, 141, 255])
        );
        assert!(
            self.0.fills("accordion-new").is_empty(),
            "The outlined tag has a transparent center"
        );
    }

    pub fn custom_frame_tint(&mut self) {
        let tint = [229, 229, 229, 128];
        assert_eq!(self.0.outline_color("accordion-custom"), Some(tint));
        assert_eq!(self.0.fills("accordion-custom"), vec![tint]);
    }

    pub fn answer_inset_with_icons(&mut self) {
        let inset = |steps: &Self| {
            steps.rect("accordion-accessible-answer").x - steps.rect("accordion-accessible").x
        };
        let before = inset(self);
        assert_eq!(before, 12.);
        let title = self.rect("accordion-accessible-title").x;
        self.option("icons");
        assert!(self.rect("accordion-accessible-title").x > title);
        assert_eq!(inset(self), before);
        self.option("icons");
        assert_eq!(inset(self), before);
        assert_eq!(self.rect("accordion-accessible-title").x, title);
    }

    pub fn open_accordion(&mut self) {
        self.answers(INITIAL, false);
        self.icons(false);
        let default = self.rect("accordion-default");
        let custom = self.rect("accordion-custom");
        assert_eq!((default.width, custom.width), (480., 480.));
        assert_eq!(default.x, custom.x);
        assert!(default.y + default.height < custom.y);
        for (group, section) in [
            (default, "accordion-default-section"),
            (custom, "accordion-custom-section"),
        ] {
            let frame = self.rect(section);
            assert!((frame.x + frame.width / 2. - group.x - group.width / 2.).abs() <= 1.);
            assert!((group.y - frame.y - 17.).abs() <= 1.);
            assert!((frame.y + frame.height - group.y - group.height - 17.).abs() <= 1.);
        }
        for header in ["accordion-account", "accordion-privacy", "accordion-help"] {
            let row = self.rect(header);
            assert_eq!(row.height, 48.);
            assert_eq!(row.x - custom.x, 6.);
            assert_eq!(row.width, custom.width - 12.);
        }
        let size = self.reads("accordion-size", "Size: Medium");
        let options = self.reads("accordion-options", "Options");
        assert!((size.x + size.width - options.x).abs() <= 1.);
        assert_eq!(size.y, options.y);
        assert!(
            (options.x + options.width
                - self.rect("accordion-default-section").x
                - self.rect("accordion-default-section").width)
                .abs()
                <= 1.
        );
        for extra in [
            "accordion-reset",
            "accordion-notices",
            "accordion-rich",
            "accordion-locked",
            "accordion-privacy-tag",
            "accordion-help-tag",
        ] {
            assert_eq!(self.0.bounds(extra), None, "Unexpected {extra}");
        }
        assert!(!self.0.outlined("accordion-default"));
        assert!(self.0.outlined("accordion-custom"));
    }
    pub fn reverse_disclosure_in_motion(&mut self) {
        use std::time::Duration;

        let next_header = |steps: &Self| steps.rect("accordion-content").y;
        let angle = |steps: &Self| {
            steps
                .0
                .angle("accordion-accessible-chevron")
                .expect("Read the disclosure angle")
        };
        let open = next_header(self);
        self.click("accessible");
        let closed = next_header(self);
        assert!(closed < open, "The closed answer takes no space");
        self.0.enable_motion();
        self.click("accessible");
        self.0.advance(Duration::from_millis(45));
        let opening = next_header(self);
        let rotation = angle(self);
        assert!(
            rotation > 0. && rotation < std::f32::consts::PI,
            "The arrow turns as the answer opens. Angle {rotation}"
        );
        assert!(
            closed < opening && opening < open,
            "The next header follows the opening answer. Closed {closed}, moving {opening}, open {open}"
        );
        self.click("accessible");
        let reversed = next_header(self);
        assert!(
            (reversed - opening).abs() <= 1.,
            "The answer reverses from its current height. Before {opening}, after {reversed}"
        );
        self.0.advance(Duration::from_millis(90));
        let closing = next_header(self);
        assert!(
            angle(self) < rotation,
            "The arrow turns back as the answer closes"
        );
        assert!(
            closed <= closing && closing < opening,
            "The answer moves toward its closed position. Closed {closed}, closing {closing}, opening {opening}"
        );
        self.0.advance(Duration::from_secs(1));
        assert_eq!(next_header(self), closed);
        assert!(angle(self).abs() < 0.01, "The closed arrow points down");
        self.answers(&["account"], false);
        self.click("accessible");
        self.0.advance(Duration::from_secs(1));
        assert_eq!(next_header(self), open);
        assert!(
            (angle(self) - std::f32::consts::PI).abs() < 0.01,
            "The open arrow points up"
        );
    }

    pub fn expand_content(&mut self) {
        self.answers(INITIAL, false);
        self.click("content");
        self.answers(&["content", "account"], false);
        let switch = self.rect("accordion-switch");
        let checkbox = self.rect("accordion-checkbox");
        let body = self.rect("accordion-content-answer");
        assert!((switch.y - body.y - body.height - 12.).abs() <= 1.);
        assert!((checkbox.x - switch.x - switch.width - 16.).abs() <= 1.);
        assert!((switch.y + switch.height / 2. - checkbox.y - checkbox.height / 2.).abs() <= 1.);
        assert!(switch.y + switch.height <= self.rect("accordion-animated").y);
    }
    pub fn activate_switch(&mut self) {
        self.expand_content();
        assert_eq!(self.0.checked("accordion-switch"), Some(false));
        self.click("switch");
        self.answers(&["content", "account"], false);
        assert_eq!(self.0.checked("accordion-switch"), Some(true));
        self.click("switch");
        assert_eq!(self.0.checked("accordion-switch"), Some(false));
    }
    pub fn select_checkbox(&mut self) {
        self.expand_content();
        assert_eq!(self.0.checked("accordion-checkbox"), Some(false));
        self.click("checkbox");
        self.answers(&["content", "account"], false);
        assert_eq!(self.0.checked("accordion-checkbox"), Some(true));
        self.click("checkbox");
        assert_eq!(self.0.checked("accordion-checkbox"), Some(false));
    }
    pub fn multiple_animation(&mut self) {
        self.option("multiple");
        self.click("animated");
        self.answers(&["accessible", "animated", "account"], false);
    }
    pub fn close_animation(&mut self) {
        self.multiple_animation();
        self.click("animated");
        self.answers(INITIAL, false);
    }
    pub fn disabled_item(&mut self) {
        self.read_animation();
        self.click("disabled-item");
        self.answers(&["animated", "account"], false);
    }
    pub fn privacy(&mut self) {
        self.answers(INITIAL, false);
        self.click("privacy");
        self.answers(&["accessible", "privacy"], false);
    }
    pub fn disable_both(&mut self) {
        self.answers(INITIAL, false);
        self.option("disabled");
        self.answers(INITIAL, true);
    }
    pub fn blocked_content(&mut self) {
        self.disable_both();
        self.click("content");
        self.answers(INITIAL, true);
    }
    pub fn enable_icons(&mut self) {
        self.icons(false);
        self.option("icons");
        self.icons(true);
        self.answers(INITIAL, false);
    }
    pub fn border(&mut self) {
        self.open_accordion();
        self.option("bordered");
        assert!(self.0.outlined("accordion-default"));
        assert!(self.0.outlined("accordion-custom"));
        self.answers(INITIAL, false);
    }
    pub fn options(&mut self) {
        self.reads("accordion-options", "Options");
        let first = self.rect("accordion-accessible");
        self.click("options");
        self.menu("option", OPTIONS, None);
        assert_eq!(self.rect("accordion-accessible"), first);
    }
    pub fn collapse(&mut self) {
        self.answers(INITIAL, false);
        self.click("accessible");
        self.answers(&["account"], false);
    }
    pub fn enter(&mut self) {
        assert!(self.0.focus("accordion-accessible"));
        self.0.key("enter");
        self.answers(&["account"], false);
    }
    pub fn space(&mut self) {
        self.collapse();
        assert!(self.0.focus("accordion-accessible"));
        self.0.key("space");
        self.answers(INITIAL, false);
    }
    pub fn tab(&mut self) {
        self.collapse();
        assert!(self.0.focus("accordion-animated"));
        self.0.key("tab");
        assert_eq!(self.0.focused().as_deref(), Some("accordion-account"));
    }
    pub fn custom_icons(&mut self) {
        self.icons(false);
    }
    pub fn help(&mut self) {
        self.answers(INITIAL, false);
        self.click("help");
        self.answers(&["accessible", "help"], false);
    }
    pub fn multiple_privacy(&mut self) {
        self.option("multiple");
        self.click("privacy");
        self.answers(&["accessible", "account", "privacy"], false);
    }
    pub fn blocked_help(&mut self) {
        self.option("disabled");
        self.answers(INITIAL, true);
        self.click("help");
        self.answers(INITIAL, true);
    }
    pub fn choose_xsmall_with_keyboard(&mut self) {
        assert!(self.0.focus("accordion-size"));
        self.0.key("enter");
        assert_eq!(self.0.focused().as_deref(), Some("accordion-size-xsmall"));
        self.0.key("down");
        assert_eq!(self.0.focused().as_deref(), Some("accordion-size-small"));
        self.0.key("up");
        assert_eq!(self.0.focused().as_deref(), Some("accordion-size-xsmall"));
        self.0.key("enter");
        self.reads("accordion-size", "Size: XSmall");
        assert_eq!(self.0.bounds("accordion-size-choices"), None);
        self.answers(INITIAL, false);
    }
    pub fn xsmall(&mut self) {
        self.size(0);
    }
    pub fn small(&mut self) {
        self.size(1);
    }
    pub fn medium(&mut self) {
        self.size(2);
    }
    pub fn large(&mut self) {
        self.size(3);
    }
    pub fn page_description(&mut self) {
        self.reads(
            "panel-description",
            "The accordion uses collapse internally to make it collapsible.",
        );
    }

    pub fn page_description_position(&mut self) {
        let title = self.rect("panel-title");
        let description = self.rect("panel-description");
        let default = self.rect("accordion-default-heading");
        assert!(description.y >= title.y + title.height);
        assert!(default.y >= description.y + description.height);
    }

    pub fn headings(&mut self) {
        let mut bottom = 0.;
        for (name, title) in [
            ("panel-title", "Accordion"),
            ("accordion-default-heading", "Default"),
            (
                "accordion-default-description",
                "Expand one item at a time by default.",
            ),
            ("accordion-custom-heading", "Custom style"),
        ] {
            let rect = self.reads(name, title);
            assert!(rect.y >= bottom);
            bottom = rect.y + rect.height;
        }
        assert_eq!(self.0.bounds("accordion-custom-description"), None);
    }
    pub fn disable_icons(&mut self) {
        self.enable_icons();
        self.option("icons");
        self.icons(false);
        self.answers(INITIAL, false);
    }
    pub fn read_accessibility(&mut self) {
        self.answers(INITIAL, false);
    }
    pub fn read_content(&mut self) {
        self.click("content");
        self.answers(&["content", "account"], false);
    }
    pub fn read_animation(&mut self) {
        self.answers(INITIAL, false);
        self.click("animated");
        self.answers(&["animated", "account"], false);
    }
    pub fn read_account(&mut self) {
        self.answers(INITIAL, false);
        let answer = self.rect("accordion-account-answer");
        let title = self.rect("accordion-account-title");
        assert_eq!(answer.x, title.x);
    }
}
