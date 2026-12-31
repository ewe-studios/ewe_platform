//! Define the five Skeleton acceptance scenarios shared across desktop modes.

use super::{
    dsl::SkeletonSteps,
    protocol::{Input, SkeletonPanel},
};

pub(super) struct SkeletonSpec<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: SkeletonPanel> SkeletonSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open_skeleton(&mut self) {
        let mut s = SkeletonSteps::new(self.panel);
        s.open().await;
        let row = s.bounds("skeleton-text-row").await;
        let avatar = s.bounds("skeleton-avatar").await;
        let first = s.bounds("skeleton-text-first").await;
        let second = s.bounds("skeleton-text-second").await;
        assert!((row.width - 360.0).abs() <= 1.0);
        assert!((avatar.width - 48.0).abs() <= 1.0 && (avatar.height - 48.0).abs() <= 1.0);
        assert!((first.left - (avatar.left + avatar.width + 12.0)).abs() <= 1.0);
        assert!((first.width - 300.0).abs() <= 1.0);
        assert!((second.width - 200.0).abs() <= 1.0);
        assert!((first.height - 16.0).abs() <= 1.0 && (second.height - 16.0).abs() <= 1.0);
        assert!((second.top - (first.top + first.height + 8.0)).abs() <= 1.0);
        assert_eq!(s.control_count().await, 0);
    }

    pub(super) async fn pulse(&mut self) {
        let mut s = SkeletonSteps::new(self.panel);
        s.open().await;
        s.act(Input::SetReducedMotion(false)).await;
        let before_avatar = s.bounds("skeleton-avatar").await;
        let before_media = s.bounds("skeleton-media").await;
        let alpha_0 = s.fill_alpha("skeleton-avatar").await;

        s.act(Input::AdvanceMs(1000)).await;
        let alpha_half = s.fill_alpha("skeleton-avatar").await;
        let mid_avatar = s.bounds("skeleton-avatar").await;
        let mid_media = s.bounds("skeleton-media").await;
        assert!(alpha_half < alpha_0);
        assert!((alpha_half - 0.5).abs() <= 0.1);
        assert!((before_avatar.width - mid_avatar.width).abs() <= 0.5);
        assert!((before_media.height - mid_media.height).abs() <= 0.5);

        s.act(Input::AdvanceMs(1000)).await;
        let alpha_end = s.fill_alpha("skeleton-avatar").await;
        assert!((alpha_end - alpha_0).abs() <= 0.1);
    }

    pub(super) async fn narrow(&mut self) {
        let mut s = SkeletonSteps::new(self.panel);
        s.open().await;
        s.act(Input::Resize(320.0, 1399.0)).await;
        let text_frame = s.bounds("skeleton-text-frame").await;
        let card_frame = s.bounds("skeleton-card-frame").await;
        let first = s.bounds("skeleton-text-first").await;
        let media = s.bounds("skeleton-media").await;
        assert!(first.left + first.width <= text_frame.left + text_frame.width + 1.0);
        assert!(card_frame.top >= text_frame.top + text_frame.height);
        assert!(media.left + media.width <= card_frame.left + card_frame.width + 1.0);
    }

    pub(super) async fn headings(&mut self) {
        let mut s = SkeletonSteps::new(self.panel);
        s.open().await;
        s.expect_text(
            "panel-description",
            "Use to show a placeholder while content is loading.",
        )
        .await;
        s.expect_text("skeleton-text-heading", "Text").await;
        s.expect_text(
            "skeleton-text-description",
            "Represents an avatar and text while profile content loads.",
        )
        .await;
        s.expect_text("skeleton-card-heading", "Card").await;
        s.expect_text(
            "skeleton-card-description",
            "Combines media and text placeholders in a content card.",
        )
        .await;
    }

    pub(super) async fn card(&mut self) {
        let mut s = SkeletonSteps::new(self.panel);
        s.open().await;
        let media = s.bounds("skeleton-media").await;
        let first = s.bounds("skeleton-card-first").await;
        let second = s.bounds("skeleton-card-second").await;
        assert!((media.width - 200.0).abs() <= 1.0 && (media.height - 180.0).abs() <= 1.0);
        assert!((first.width - 200.0).abs() <= 1.0 && (first.height - 16.0).abs() <= 1.0);
        assert!((second.width - 200.0).abs() <= 1.0 && (second.height - 16.0).abs() <= 1.0);
        assert!((media.left - first.left).abs() <= 1.0 && (first.left - second.left).abs() <= 1.0);
        assert!((first.top - (media.top + media.height + 8.0)).abs() <= 1.0);
        assert!((second.top - (first.top + first.height + 8.0)).abs() <= 1.0);

        let initial_focus = s.focused().await;
        for shape in [
            "skeleton-avatar",
            "skeleton-text-first",
            "skeleton-text-second",
            "skeleton-media",
            "skeleton-card-first",
            "skeleton-card-second",
        ] {
            s.act(Input::ClickShape(shape)).await;
            assert_eq!(
                s.focused().await,
                initial_focus,
                "Focus after clicking {shape}"
            );
        }
    }
}
