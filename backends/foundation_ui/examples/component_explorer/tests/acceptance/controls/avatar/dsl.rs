use super::protocol::{Action, AvatarPanel, Groups, Portrait, Preview, Size};

pub(super) struct AvatarDsl<'a, D>(&'a mut D);

impl<'a, D: AvatarPanel> AvatarDsl<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self(panel)
    }

    pub(super) async fn given_the_avatar_panel_is_open(&mut self) {
        assert_eq!(
            self.0.title().await.as_deref(),
            Some("Avatar"),
            "Open Avatar"
        );
    }

    pub(super) async fn given_jason_has_a_portrait(&mut self) {
        self.given_the_avatar_panel_is_open().await;
        let portrait = self.0.portrait().await;
        self.then_jason_has_a_portrait(&portrait);
    }

    pub(super) async fn given_i_removed_the_portrait(&mut self) {
        self.given_jason_has_a_portrait().await;
        self.0.perform(Action::ClickRemove).await;
        let portrait = self.0.portrait().await;
        self.then_jason_shows_initials(&portrait);
    }

    pub(super) async fn given_i_reopened_avatar_and_focused_restore(&mut self) {
        self.given_i_removed_the_portrait().await;
        self.0.perform(Action::Back).await;
        self.0.perform(Action::OpenAvatar).await;
        self.given_the_avatar_panel_is_open().await;
        let portrait = self.0.portrait().await;
        self.then_jason_shows_initials(&portrait);
        self.0.perform(Action::FocusRestore).await;
    }

    pub(super) async fn given_overflow_is_hidden(&mut self) {
        self.given_the_avatar_panel_is_open().await;
        let groups = self.0.groups().await;
        self.then_the_groups_keep_their_member_limits(&groups);
        self.then_the_optional_indicators_are_hidden(&groups);
    }

    pub(super) async fn given_overflow_is_shown(&mut self) {
        self.given_overflow_is_hidden().await;
        self.0.perform(Action::ToggleOverflow).await;
        let groups = self.0.groups().await;
        self.then_each_group_shows_its_own_indicator(&groups);
    }

    pub(super) async fn given_medium_is_selected(&mut self) {
        self.given_the_avatar_panel_is_open().await;
        let selected = self.0.size_selected(Size::Medium).await;
        self.then_the_requested_size_is_selected(selected);
    }

    pub(super) async fn given_large_is_selected(&mut self) {
        self.given_medium_is_selected().await;
        self.0.perform(Action::SelectSize(Size::Large)).await;
        let selected = self.0.size_selected(Size::Large).await;
        self.then_the_requested_size_is_selected(selected);
    }

    pub(super) async fn when_i_read_the_portrait_examples(&mut self) -> Portrait {
        self.0.portrait().await
    }

    pub(super) async fn when_i_click_remove_image(&mut self) -> Portrait {
        self.0.perform(Action::ClickRemove).await;
        self.0.portrait().await
    }

    pub(super) async fn when_i_press_enter_on_restore_image(&mut self) -> Portrait {
        self.0.perform(Action::RestoreWithEnter).await;
        self.0.portrait().await
    }

    pub(super) async fn when_i_go_back_to_the_gallery(&mut self) -> Preview {
        self.0.perform(Action::Back).await;
        self.0.preview().await
    }

    pub(super) async fn when_i_read_the_groups(&mut self) -> Groups {
        self.0.groups().await
    }

    pub(super) async fn when_i_toggle_overflow(&mut self) -> Groups {
        self.0.perform(Action::ToggleOverflow).await;
        self.0.groups().await
    }

    pub(super) async fn when_i_select_size(&mut self, size: Size) -> Option<bool> {
        self.0.perform(Action::SelectSize(size)).await;
        self.0.size_selected(size).await
    }

    pub(super) async fn when_i_reset_the_portrait(&mut self) -> Portrait {
        self.0.perform(Action::Reset).await;
        self.0.portrait().await
    }

    pub(super) async fn when_i_reset_the_size(&mut self) -> Option<bool> {
        self.0.perform(Action::Reset).await;
        self.0.size_selected(Size::Medium).await
    }

    pub(super) fn then_jason_has_a_portrait(&self, portrait: &Portrait) {
        assert!(portrait.shows_picture, "Show Jason Lee's portrait");
    }

    pub(super) fn then_jason_shows_initials(&self, portrait: &Portrait) {
        assert!(!portrait.shows_picture, "Hide the removed portrait");
        assert_eq!(
            portrait.text.as_deref(),
            Some("JL"),
            "Show Jason Lee's initials"
        );
    }

    pub(super) fn then_the_other_examples_keep_their_content(&self, portrait: &Portrait) {
        assert_eq!(
            portrait.initials_example.as_deref(),
            Some("JL"),
            "Keep the initials example"
        );
        assert!(portrait.anonymous_has_picture, "Keep the unnamed portrait");
    }

    pub(super) fn then_the_images_have_names(&self, portrait: &Portrait) {
        for label in ["Jason Lee", "User", "Building"] {
            assert!(
                portrait.image_labels.iter().any(|actual| actual == label),
                "Expose image {label}"
            );
        }
    }

    pub(super) fn then_restore_keeps_keyboard_focus(&self, portrait: &Portrait) {
        assert!(
            portrait.control_has_focus,
            "Keep keyboard focus on the image control"
        );
    }

    pub(super) fn then_the_preview_keeps_initials_and_focus(&self, preview: &Preview) {
        assert_eq!(
            preview.text.as_deref(),
            Some("JL"),
            "Keep the initials in the gallery"
        );
        assert!(preview.card_has_focus, "Return focus to the Avatar card");
    }

    pub(super) fn then_the_groups_keep_their_member_limits(&self, groups: &Groups) {
        assert_eq!(
            groups.default_members,
            [1, 2, 3],
            "Show the first three default members"
        );
        assert_eq!(
            groups.limited_members,
            [1, 2, 3, 4, 5],
            "Show the first five limited members"
        );
    }

    pub(super) fn then_the_optional_indicators_are_hidden(&self, groups: &Groups) {
        assert_eq!(groups.default_ellipsis, None, "Hide the default ellipsis");
        assert_eq!(groups.initials_count, None, "Hide the initials count");
        self.check_limited_ellipsis(groups);
    }

    pub(super) fn then_each_group_shows_its_own_indicator(&self, groups: &Groups) {
        assert_eq!(
            groups.default_ellipsis.as_deref(),
            Some("⋯"),
            "Show the default ellipsis"
        );
        assert_eq!(
            groups.initials_count.as_deref(),
            Some("+3"),
            "Show three more people"
        );
        self.check_limited_ellipsis(groups);
    }

    pub(super) fn then_the_requested_size_is_selected(&self, selected: Option<bool>) {
        assert_eq!(selected, Some(true), "Select the expected Avatar size");
    }

    fn check_limited_ellipsis(&self, groups: &Groups) {
        assert_eq!(
            groups.limited_ellipsis.as_deref(),
            Some("⋯"),
            "Keep the limited group ellipsis"
        );
    }
}
