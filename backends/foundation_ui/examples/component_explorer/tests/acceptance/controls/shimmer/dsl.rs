//! Provide domain steps for the Shimmer acceptance specification.

use super::protocol::{Input, Rect, ShimmerPanel, Sweep};

pub(super) struct ShimmerSteps<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: ShimmerPanel> ShimmerSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(self.panel.act(Input::OpenShimmer).await, "Open Shimmer");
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

    pub(super) async fn sweep(&mut self, name: &str) -> Option<Sweep> {
        self.panel.sweep(name).await
    }

    pub(super) async fn has_node(&mut self, name: &str) -> bool {
        self.panel.has_node(name).await
    }
}
