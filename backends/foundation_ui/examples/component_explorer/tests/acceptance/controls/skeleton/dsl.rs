//! Provide domain steps for the Skeleton acceptance specification.

use super::protocol::{Input, Rect, SkeletonPanel};

pub(super) struct SkeletonSteps<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: SkeletonPanel> SkeletonSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(self.panel.act(Input::OpenSkeleton).await, "Open Skeleton");
    }

    pub(super) async fn act(&mut self, input: Input) {
        assert!(self.panel.act(input).await, "Run {input:?}");
    }

    pub(super) async fn expect_text(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.text(name).await.as_deref(),
            Some(expected),
            "Text on {name}"
        );
    }

    pub(super) async fn bounds(&mut self, name: &str) -> Rect {
        self.panel
            .bounds(name)
            .await
            .unwrap_or_else(|| panic!("Measure {name}"))
    }

    pub(super) async fn fill_alpha(&mut self, name: &str) -> f32 {
        self.panel
            .fill_alpha(name)
            .await
            .unwrap_or_else(|| panic!("Read fill alpha on {name}"))
    }

    pub(super) async fn focused(&mut self) -> Option<String> {
        self.panel.focused_name().await
    }

    pub(super) async fn control_count(&mut self) -> usize {
        self.panel.control_count().await
    }
}
