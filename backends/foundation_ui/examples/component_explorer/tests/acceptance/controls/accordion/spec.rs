//! Follow the gallery cases in story 52.

use super::{
    dsl::{Steps, INITIAL, OPTIONS},
    protocol::Panel,
};

impl<D: Panel> Steps<D> {
    pub async fn new_tag_outline(&mut self) {
        self.reads("accordion-new", "New").await;
        if self.0.supports_paint_inspection() {
            assert_eq!(
                self.0.outline_color("accordion-new").await,
                Some([116, 197, 141, 255])
            );
            assert!(
                self.0.fills("accordion-new").await.is_empty(),
                "The outlined tag has a transparent center"
            );
        }
    }

    pub async fn custom_frame_tint(&mut self) {
        self.rect("accordion-custom").await;
        if self.0.supports_paint_inspection() {
            let tint = [229, 229, 229, 128];
            assert_eq!(self.0.outline_color("accordion-custom").await, Some(tint));
            assert_eq!(self.0.fills("accordion-custom").await, vec![tint]);
        }
    }

    pub async fn answer_inset_with_icons(&mut self) {
        let initial_title = self.rect("accordion-accessible-title").await.x;
        let before = self.rect("accordion-accessible-answer").await.x
            - self.rect("accordion-accessible").await.x;
        if self.0.enforces_desktop_px() {
            assert_eq!(before, 12.);
        }
        self.option("icons").await;
        let title_with_icons = self.rect("accordion-accessible-title").await.x;
        assert!(title_with_icons > initial_title);
        if self.0.enforces_desktop_px() {
            let during = self.rect("accordion-accessible-answer").await.x
                - self.rect("accordion-accessible").await.x;
            assert_eq!(during, before);
        }
        self.option("icons").await;
        if self.0.enforces_desktop_px() {
            let after = self.rect("accordion-accessible-answer").await.x
                - self.rect("accordion-accessible").await.x;
            assert_eq!(after, before);
            assert_eq!(
                self.rect("accordion-accessible-title").await.x,
                initial_title
            );
        }
    }

    pub async fn open_accordion(&mut self) {
        self.answers(INITIAL, false).await;
        self.icons(false).await;
        let default = self.rect("accordion-default").await;
        let custom = self.rect("accordion-custom").await;
        if self.0.enforces_desktop_px() {
            assert_eq!((default.width, custom.width), (480., 480.));
            assert_eq!(default.x, custom.x);
            assert!(default.y + default.height < custom.y);
            for (group, section) in [
                (default, "accordion-default-section"),
                (custom, "accordion-custom-section"),
            ] {
                let frame = self.rect(section).await;
                assert!((frame.x + frame.width / 2. - group.x - group.width / 2.).abs() <= 1.);
                assert!((group.y - frame.y - 17.).abs() <= 1.);
                assert!((frame.y + frame.height - group.y - group.height - 17.).abs() <= 1.);
            }
            for header in ["accordion-account", "accordion-privacy", "accordion-help"] {
                let row = self.rect(header).await;
                assert_eq!(row.height, 48.);
                assert_eq!(row.x - custom.x, 6.);
                assert_eq!(row.width, custom.width - 12.);
            }
        }
        let size = self.reads("accordion-size", "Size: Medium").await;
        let options = self.reads("accordion-options", "Options").await;
        assert!(size.x + size.width <= options.x + 1.);
        if self.0.enforces_desktop_px() {
            assert_eq!(size.y, options.y);
            assert!(
                (options.x + options.width
                    - self.rect("accordion-default-section").await.x
                    - self.rect("accordion-default-section").await.width)
                    .abs()
                    <= 1.
            );
        }
        for extra in [
            "accordion-reset",
            "accordion-notices",
            "accordion-rich",
            "accordion-locked",
            "accordion-privacy-tag",
            "accordion-help-tag",
        ] {
            assert_eq!(self.0.bounds(extra).await, None, "Unexpected {extra}");
        }
        if self.0.supports_paint_inspection() {
            assert!(!self.0.outlined("accordion-default").await);
            assert!(self.0.outlined("accordion-custom").await);
        }
    }

    pub async fn reverse_disclosure_in_motion(&mut self) {
        use std::time::Duration;

        let open = self.rect("accordion-content").await.y;
        self.click("accessible").await;
        let closed = self.rect("accordion-content").await.y;
        assert!(closed < open, "The closed answer takes no space");
        self.0.enable_motion().await;
        self.click("accessible").await;
        self.0.advance(Duration::from_millis(45)).await;
        let opening = self.rect("accordion-content").await.y;
        let rotation = self
            .0
            .angle("accordion-accessible-chevron")
            .await
            .expect("Read the disclosure angle");
        assert!(
            rotation > 0. && rotation < std::f32::consts::PI,
            "The arrow turns as the answer opens. Angle {rotation}"
        );
        assert!(
            closed < opening && opening < open,
            "The next header follows the opening answer. Closed {closed}, moving {opening}, open {open}"
        );
        self.click("accessible").await;
        let reversed = self.rect("accordion-content").await.y;
        assert!(
            (reversed - opening).abs() <= 1.,
            "The answer reverses from its current height. Before {opening}, after {reversed}"
        );
        self.0.advance(Duration::from_millis(90)).await;
        let closing = self.rect("accordion-content").await.y;
        let closing_angle = self
            .0
            .angle("accordion-accessible-chevron")
            .await
            .expect("Read the disclosure angle");
        assert!(
            closing_angle < rotation,
            "The arrow turns back as the answer closes"
        );
        assert!(
            closed <= closing && closing < opening,
            "The answer moves toward its closed position. Closed {closed}, closing {closing}, opening {opening}"
        );
        self.0.advance(Duration::from_secs(1)).await;
        assert_eq!(self.rect("accordion-content").await.y, closed);
        let final_closed_angle = self
            .0
            .angle("accordion-accessible-chevron")
            .await
            .expect("Read the disclosure angle");
        assert!(
            final_closed_angle.abs() < 0.01,
            "The closed arrow points down"
        );
        self.answers(&["account"], false).await;
        self.click("accessible").await;
        self.0.advance(Duration::from_secs(1)).await;
        assert_eq!(self.rect("accordion-content").await.y, open);
        let final_open_angle = self
            .0
            .angle("accordion-accessible-chevron")
            .await
            .expect("Read the disclosure angle");
        assert!(
            (final_open_angle - std::f32::consts::PI).abs() < 0.01,
            "The open arrow points up"
        );
    }

    pub async fn expand_content(&mut self) {
        self.answers(INITIAL, false).await;
        self.click("content").await;
        self.answers(&["content", "account"], false).await;
        let switch = self.rect("accordion-switch").await;
        let checkbox = self.rect("accordion-checkbox").await;
        let body = self.rect("accordion-content-answer").await;
        if self.0.enforces_desktop_px() {
            assert!((switch.y - body.y - body.height - 12.).abs() <= 1.);
            assert!((checkbox.x - switch.x - switch.width - 16.).abs() <= 1.);
            assert!(
                (switch.y + switch.height / 2. - checkbox.y - checkbox.height / 2.).abs() <= 1.
            );
            assert!(switch.y + switch.height <= self.rect("accordion-animated").await.y);
        } else {
            assert!(switch.y >= body.y + body.height - 2.);
            assert!(checkbox.x >= switch.x + switch.width);
        }
    }

    pub async fn activate_switch(&mut self) {
        self.expand_content().await;
        assert_eq!(self.0.checked("accordion-switch").await, Some(false));
        self.click("switch").await;
        self.answers(&["content", "account"], false).await;
        assert_eq!(self.0.checked("accordion-switch").await, Some(true));
        self.click("switch").await;
        assert_eq!(self.0.checked("accordion-switch").await, Some(false));
    }

    pub async fn select_checkbox(&mut self) {
        self.expand_content().await;
        assert_eq!(self.0.checked("accordion-checkbox").await, Some(false));
        self.click("checkbox").await;
        self.answers(&["content", "account"], false).await;
        assert_eq!(self.0.checked("accordion-checkbox").await, Some(true));
        self.click("checkbox").await;
        assert_eq!(self.0.checked("accordion-checkbox").await, Some(false));
    }

    pub async fn multiple_animation(&mut self) {
        self.option("multiple").await;
        self.click("animated").await;
        self.answers(&["accessible", "animated", "account"], false)
            .await;
    }

    pub async fn close_animation(&mut self) {
        self.multiple_animation().await;
        self.click("animated").await;
        self.answers(INITIAL, false).await;
    }

    pub async fn disabled_item(&mut self) {
        self.read_animation().await;
        self.click("disabled-item").await;
        self.answers(&["animated", "account"], false).await;
    }

    pub async fn privacy(&mut self) {
        self.answers(INITIAL, false).await;
        self.click("privacy").await;
        self.answers(&["accessible", "privacy"], false).await;
    }

    pub async fn disable_both(&mut self) {
        self.answers(INITIAL, false).await;
        self.option("disabled").await;
        self.answers(INITIAL, true).await;
    }

    pub async fn blocked_content(&mut self) {
        self.disable_both().await;
        self.click("content").await;
        self.answers(INITIAL, true).await;
    }

    pub async fn enable_icons(&mut self) {
        self.icons(false).await;
        self.option("icons").await;
        self.icons(true).await;
        self.answers(INITIAL, false).await;
    }

    pub async fn border(&mut self) {
        self.open_accordion().await;
        self.option("bordered").await;
        if self.0.supports_paint_inspection() {
            assert!(self.0.outlined("accordion-default").await);
            assert!(self.0.outlined("accordion-custom").await);
        }
        self.answers(INITIAL, false).await;
    }

    pub async fn options(&mut self) {
        self.reads("accordion-options", "Options").await;
        let first = self.rect("accordion-accessible").await;
        self.click("options").await;
        self.menu("option", OPTIONS, None).await;
        if self.0.enforces_desktop_px() {
            assert_eq!(self.rect("accordion-accessible").await, first);
        }
    }

    pub async fn collapse(&mut self) {
        self.answers(INITIAL, false).await;
        self.click("accessible").await;
        self.answers(&["account"], false).await;
    }

    pub async fn enter(&mut self) {
        assert!(self.0.focus("accordion-accessible").await);
        self.0.key("enter").await;
        self.answers(&["account"], false).await;
    }

    pub async fn space(&mut self) {
        self.collapse().await;
        assert!(self.0.focus("accordion-accessible").await);
        self.0.key("space").await;
        self.answers(INITIAL, false).await;
    }

    pub async fn tab(&mut self) {
        self.collapse().await;
        assert!(self.0.focus("accordion-animated").await);
        self.0.key("tab").await;
        assert_eq!(self.0.focused().await.as_deref(), Some("accordion-account"));
    }

    pub async fn custom_icons(&mut self) {
        self.icons(false).await;
    }

    pub async fn help(&mut self) {
        self.answers(INITIAL, false).await;
        self.click("help").await;
        self.answers(&["accessible", "help"], false).await;
    }

    pub async fn multiple_privacy(&mut self) {
        self.option("multiple").await;
        self.click("privacy").await;
        self.answers(&["accessible", "account", "privacy"], false)
            .await;
    }

    pub async fn blocked_help(&mut self) {
        self.option("disabled").await;
        self.answers(INITIAL, true).await;
        self.click("help").await;
        self.answers(INITIAL, true).await;
    }

    pub async fn choose_xsmall_with_keyboard(&mut self) {
        assert!(self.0.focus("accordion-size").await);
        self.0.key("enter").await;
        assert_eq!(
            self.0.focused().await.as_deref(),
            Some("accordion-size-xsmall")
        );
        self.0.key("down").await;
        assert_eq!(
            self.0.focused().await.as_deref(),
            Some("accordion-size-small")
        );
        self.0.key("up").await;
        assert_eq!(
            self.0.focused().await.as_deref(),
            Some("accordion-size-xsmall")
        );
        self.0.key("enter").await;
        self.reads("accordion-size", "Size: XSmall").await;
        assert_eq!(self.0.bounds("accordion-size-choices").await, None);
        self.answers(INITIAL, false).await;
    }

    pub async fn xsmall(&mut self) {
        self.size(0).await;
    }

    pub async fn small(&mut self) {
        self.size(1).await;
    }

    pub async fn medium(&mut self) {
        self.size(2).await;
    }

    pub async fn large(&mut self) {
        self.size(3).await;
    }

    pub async fn page_description(&mut self) {
        self.reads(
            "panel-description",
            "The accordion uses collapse internally to make it collapsible.",
        )
        .await;
    }

    pub async fn page_description_position(&mut self) {
        let title = self.rect("panel-title").await;
        let description = self.rect("panel-description").await;
        let default = self.rect("accordion-default-heading").await;
        assert!(description.y >= title.y + title.height);
        assert!(default.y >= description.y + description.height);
    }

    pub async fn headings(&mut self) {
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
            let rect = self.reads(name, title).await;
            if self.0.enforces_desktop_px() {
                assert!(rect.y >= bottom);
            }
            bottom = rect.y + rect.height;
        }
        assert_eq!(self.0.bounds("accordion-custom-description").await, None);
    }

    pub async fn disable_icons(&mut self) {
        self.enable_icons().await;
        self.option("icons").await;
        self.icons(false).await;
        self.answers(INITIAL, false).await;
    }

    pub async fn read_accessibility(&mut self) {
        self.answers(INITIAL, false).await;
    }

    pub async fn read_content(&mut self) {
        self.click("content").await;
        self.answers(&["content", "account"], false).await;
    }

    pub async fn read_animation(&mut self) {
        self.answers(INITIAL, false).await;
        self.click("animated").await;
        self.answers(&["animated", "account"], false).await;
    }

    pub async fn read_account(&mut self) {
        self.answers(INITIAL, false).await;
        let answer = self.rect("accordion-account-answer").await;
        let title = self.rect("accordion-account-title").await;
        if self.0.enforces_desktop_px() {
            assert_eq!(answer.x, title.x);
        }
    }
}
