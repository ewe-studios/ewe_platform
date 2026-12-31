//! Compare the visible result after a user action.
use super::protocol::{
    BubblePage,
    Part::{self, *},
    Region,
};
pub(super) struct Gallery<'a, D>(pub &'a mut D);
impl<D: BubblePage> Gallery<'_, D> {
    pub async fn reads(&mut self, part: Part, text: &str) {
        assert_eq!(self.0.text(part).await.as_deref(), Some(text), "{part:?}");
    }
    pub async fn absent(&mut self, part: Part) {
        assert_eq!(self.0.text(part).await, None, "{part:?}");
        assert!(!self.0.has_bounds(part).await, "Unexpected {part:?}");
    }
    pub async fn ordered(&mut self, rows: &[(Part, &str)]) -> Vec<Region> {
        let mut bottom = None;
        let mut regions = Vec::new();
        for &(part, text) in rows {
            self.reads(part, text).await;
            let region = self.0.region(part).await;
            if let Some(y) = bottom {
                assert!(region.top >= y, "{part:?} overlaps the previous line");
            }
            bottom = Some(region.bottom);
            regions.push(region);
        }
        regions
    }
    pub async fn fixed_counts(&mut self) {
        self.reads(Like, "👍 2").await;
        self.reads(Sparkle, "✨ 1").await;
        assert!(
            !self.0.selected(Like).await,
            "The sample has no selected reaction"
        );
    }
    pub async fn collapsed(&mut self) {
        self.reads(
            Review,
            "The accessibility review found two focus states that need more contrast.",
        )
        .await;
        self.reads(Disclosure, "Show more").await;
        self.absent(FocusRings).await;
        self.absent(MenuAdvice).await;
    }
    pub async fn details(&mut self) {
        self.ordered(&[
            (ErrorTitle, "Build command failed"),
            (ErrorReason, "The workspace lockfile could not be found."),
        ])
        .await;
    }
    pub async fn closed(&mut self) {
        self.absent(ErrorTitle).await;
        self.absent(ErrorReason).await;
        self.reads(Failure, "The build command could not finish.")
            .await;
    }

    pub async fn visible(&mut self, part: Part) -> Region {
        let viewport = self.0.region(Viewport).await;
        let item = self.0.region(part).await;
        assert!(
            item.left >= viewport.left
                && item.right <= viewport.right
                && item.top >= viewport.top
                && item.bottom <= viewport.bottom,
            "{part:?} clipped: {item:?} in {viewport:?}"
        );
        item
    }

    pub async fn one_tab(&mut self, from: Part, to: Part) {
        assert!(
            self.0.focused(from).await,
            "Expected focus on {from:?} before Tab"
        );
        self.fixed_counts().await;
        self.0.press("tab").await;
        assert!(
            self.0.focused(to).await,
            "One Tab from {from:?} must reach {to:?}"
        );
        self.visible(to).await;
        self.fixed_counts().await;
        assert_eq!(self.0.destinations().await, Vec::<String>::new());
    }

    pub async fn show_hint(&mut self, control: Part, away: Part, label: &str) -> Vec<Region> {
        self.0.reveal(control).await;
        self.0.hover(away).await;
        assert!(!self.0.shows_hint(label).await);
        let before = self.0.painted_boxes().await;
        let button = self.visible(control).await;
        self.0.hover(control).await;
        assert!(
            self.0.shows_hint(label).await,
            "Missing visible hint {label}"
        );
        // The live window must paint a separate surface near the hovered control.
        let overlays = self
            .0
            .painted_boxes()
            .await
            .into_iter()
            .filter(|b| {
                b.width() > button.width()
                    && b.height() > 0.
                    && b.left < button.right
                    && b.right > button.left
                    && b.top < button.bottom + button.height()
                    && b.bottom > button.top - button.height()
                    && !before.iter().any(|old| same_box(old, b))
            })
            .collect::<Vec<_>>();
        assert!(!overlays.is_empty(), "No new hint surface for {label}");
        overlays
    }

    pub async fn leave_hint(&mut self, control: Part, away: Part, label: &str) {
        let overlays = self.show_hint(control, away, label).await;
        self.0.hover(away).await;
        assert!(!self.0.shows_hint(label).await);
        let after = self.0.painted_boxes().await;
        assert!(
            !overlays
                .iter()
                .any(|hint| after.iter().any(|b| same_box(hint, b))),
            "Hint stays visible: {label}"
        );
    }

    pub async fn message_treatment(&mut self, part: Part, outgoing: bool) {
        let face = self.0.face(part).await;
        let fill = face.fill.expect("Paint the message background");
        assert!(fill.gray() && face.text.gray(), "{part:?}");
        if outgoing {
            assert!(fill.0 < 0.2 && face.text.0 > 0.9, "{part:?}");
        } else {
            assert!(
                (0.85..1.).contains(&fill.0) && face.text.0 < 0.3,
                "{part:?}"
            );
        }
    }
}

fn same_box(a: &Region, b: &Region) -> bool {
    (a.left - b.left).abs() < 1.
        && (a.top - b.top).abs() < 1.
        && (a.bottom - b.bottom).abs() < 1.
        && (a.right - b.right).abs() < 1.
}

pub(super) fn near(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() <= 1.,
        "Expected {expected} pixels, measured {actual}"
    );
}
