//! Define the 12 `GroupBox` acceptance scenarios shared across desktop modes.

use super::{
    dsl::GroupBoxSteps,
    protocol::{GroupBoxPanel, Input},
};

pub(super) struct GroupBoxSpec<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: GroupBoxPanel> GroupBoxSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open_group_box(&mut self) {
        let mut s = GroupBoxSteps::new(self.panel);
        s.open().await;
        s.expect_text("group-box-default-heading", "Default").await;
        s.expect_text("group-box-default-title", "Email notifications")
            .await;
        assert!(s.has_node("group-box-email-all").await);
        assert!(s.has_node("group-box-email-product").await);
        assert!(s.has_node("group-box-email-account").await);
        s.expect_text("group-box-save-preferences", "Save preferences")
            .await;

        s.expect_text("group-box-filled-heading", "Filled").await;
        s.expect_text("group-box-filled-title", "Contributions & activity")
            .await;
        s.expect_text(
            "group-box-filled-footer",
            "Private contributions never reveal repository names.",
        )
        .await;

        s.expect_text("group-box-outlined-heading", "Outlined")
            .await;
        s.expect_text("group-box-outlined-title", "Appearance")
            .await;
        assert!(s.has_node("group-box-appearance-light").await);
        assert!(s.has_node("group-box-appearance-dark").await);
        assert!(s.has_node("group-box-appearance-system").await);

        s.expect_text("group-box-without-title-heading", "Without Title")
            .await;
        assert!(s.has_node("group-box-without-title-private-profile").await);
        s.expect_text("group-box-custom-heading", "Custom Style")
            .await;

        // Verify both centered 512px action buttons align with their section frames.
        let default_frame = s.bounds("group-box-default-frame").await;
        let save_prefs = s.bounds("group-box-save-preferences").await;
        let frame_cx = default_frame.left + default_frame.width / 2.0;
        let btn_cx = save_prefs.left + save_prefs.width / 2.0;
        assert!(
            (frame_cx - btn_cx).abs() <= 1.0,
            "Center mismatch: frame {frame_cx} vs button {btn_cx}"
        );
    }

    pub(super) async fn change_product_updates(&mut self) {
        let mut s = GroupBoxSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("group-box-email-product")).await);
        assert_eq!(s.checked("group-box-email-all").await, Some(false));
        assert_eq!(s.checked("group-box-email-product").await, Some(true));
        assert_eq!(s.checked("group-box-email-account").await, Some(false));
        assert_eq!(s.checked("group-box-appearance-system").await, Some(true));
    }

    pub(super) async fn change_private_contributions(&mut self) {
        let mut s = GroupBoxSteps::new(self.panel);
        s.open().await;
        assert!(
            s.act(Input::Enter("group-box-filled-private-contributions"))
                .await
        );
        assert_eq!(
            s.checked("group-box-filled-private-profile").await,
            Some(true)
        );
        assert_eq!(
            s.checked("group-box-filled-private-contributions").await,
            Some(true)
        );
        assert_eq!(
            s.checked("group-box-without-title-private-profile").await,
            Some(true)
        );
        s.expect_text(
            "group-box-filled-footer",
            "Private contributions never reveal repository names.",
        )
        .await;
    }

    pub(super) async fn choose_dark(&mut self) {
        let mut s = GroupBoxSteps::new(self.panel);
        s.open().await;
        assert_eq!(s.checked("group-box-appearance-system").await, Some(true));
        assert!(s.act(Input::Enter("group-box-appearance-dark")).await);
        assert_eq!(s.checked("group-box-appearance-light").await, Some(false));
        assert_eq!(s.checked("group-box-appearance-dark").await, Some(true));
        assert_eq!(s.checked("group-box-appearance-system").await, Some(false));
    }

    pub(super) async fn read_custom_style(&mut self) {
        let mut s = GroupBoxSteps::new(self.panel);
        s.open().await;
        assert!(!s.has_node("group-box-without-title-title").await);
        let box_rect = s.bounds("group-box-without-title").await;
        let content_rect = s.bounds("group-box-without-title-content").await;
        assert!(
            (box_rect.top - content_rect.top).abs() <= 1.0,
            "Without Title must reserve no title gap"
        );
        s.expect_text("group-box-custom-title", "This is a custom style")
            .await;
        s.expect_text(
            "group-box-custom-body",
            "You can use title_style to customize the style of the title. And any style in GroupBox will apply to the content container.",
        )
        .await;
        let custom_title = s.bounds("group-box-custom-title").await;
        let custom_content = s.bounds("group-box-custom-content").await;
        assert!(custom_title.top < custom_content.top);
        assert!(custom_content.height > 20.0);
    }

    pub(super) async fn compare_visible_headings_and_descriptions(&mut self) {
        let mut s = GroupBoxSteps::new(self.panel);
        s.open().await;
        s.expect_text("panel-title", "GroupBox").await;
        s.expect_text(
            "panel-description",
            "A styled container element that with an optional title to groups related content together.",
        )
        .await;
    }

    pub(super) async fn inspect_initial_settings(&mut self) {
        let mut s = GroupBoxSteps::new(self.panel);
        s.open().await;
        assert_eq!(s.checked("group-box-email-all").await, Some(false));
        assert_eq!(s.checked("group-box-email-product").await, Some(false));
        assert_eq!(s.checked("group-box-email-account").await, Some(false));
        assert_eq!(s.checked("group-box-appearance-system").await, Some(true));
        assert_eq!(s.checked("group-box-appearance-light").await, Some(false));
        assert_eq!(s.checked("group-box-appearance-dark").await, Some(false));
        assert_eq!(
            s.checked("group-box-filled-private-profile").await,
            Some(true)
        );
        assert_eq!(
            s.checked("group-box-without-title-private-profile").await,
            Some(true)
        );
        assert_eq!(
            s.checked("group-box-filled-private-contributions").await,
            Some(false)
        );
    }

    pub(super) async fn turn_off_without_title_switch(&mut self) {
        let mut s = GroupBoxSteps::new(self.panel);
        s.open().await;
        assert!(
            s.act(Input::Enter("group-box-without-title-private-profile"))
                .await
        );
        assert_eq!(
            s.checked("group-box-filled-private-profile").await,
            Some(true)
        );
        assert_eq!(
            s.checked("group-box-without-title-private-profile").await,
            Some(false)
        );
    }

    pub(super) async fn choose_light(&mut self) {
        let mut s = GroupBoxSteps::new(self.panel);
        s.open().await;
        let dark_before = s.is_dark().await;
        assert!(s.act(Input::Enter("group-box-appearance-light")).await);
        assert_eq!(s.checked("group-box-appearance-light").await, Some(true));
        assert_eq!(s.checked("group-box-appearance-dark").await, Some(false));
        assert_eq!(s.checked("group-box-appearance-system").await, Some(false));
        assert_eq!(s.is_dark().await, dark_before);
    }

    pub(super) async fn select_system_with_keyboard(&mut self) {
        let mut s = GroupBoxSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("group-box-appearance-dark")).await);
        assert!(s.act(Input::Focus("group-box-appearance-dark")).await);
        s.act(Input::PressKey("down")).await;
        assert_eq!(
            s.focused().await.as_deref(),
            Some("group-box-appearance-system")
        );
        assert_eq!(s.checked("group-box-appearance-system").await, Some(true));
        assert_eq!(s.checked("group-box-appearance-dark").await, Some(false));
        assert_eq!(s.checked("group-box-email-all").await, Some(false));
        assert_eq!(s.checked("group-box-email-product").await, Some(false));
        assert_eq!(s.checked("group-box-email-account").await, Some(false));
    }

    pub(super) async fn choose_save_preferences(&mut self) {
        let mut s = GroupBoxSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("group-box-email-product")).await);
        assert!(s.act(Input::Enter("group-box-save-preferences")).await);
        assert_eq!(s.checked("group-box-email-product").await, Some(true));
        assert_eq!(s.checked("group-box-email-all").await, Some(false));
        assert_eq!(s.checked("group-box-email-account").await, Some(false));
        assert!(!s.modal_open().await);
    }

    pub(super) async fn compare_privacy_labels(&mut self) {
        let mut s = GroupBoxSteps::new(self.panel);
        s.open().await;
        s.expect_text(
            "group-box-filled-private-profile",
            "Make profile private and hide activity",
        )
        .await;
        s.expect_text(
            "group-box-without-title-private-profile",
            "Make profile private and hide activity",
        )
        .await;
        s.expect_text(
            "group-box-filled-private-contributions",
            "Include private contributions on my profile",
        )
        .await;
        s.expect_text(
            "group-box-filled-footer",
            "Private contributions never reveal repository names.",
        )
        .await;
    }
}
