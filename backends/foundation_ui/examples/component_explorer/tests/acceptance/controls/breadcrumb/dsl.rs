//! Keep assertions independent of the surface driver.

use super::protocol::{Breadcrumb, Level, Section};

pub(super) struct Steps<D>(pub D);

impl<D: Breadcrumb> Steps<D> {
    pub(super) async fn given_selection(&mut self, level: Level, expected: &str) {
        self.0.click(level).await;
        self.report(Some(expected)).await;
    }

    pub(super) async fn report(&mut self, expected: Option<&str>) {
        assert_eq!(self.0.selection().await.as_deref(), expected);
        assert!(!self.0.has_reset().await, "The example has no Reset action");
    }

    pub(super) async fn original_paths(&mut self) {
        let [plain, active] = self.0.paths().await;
        assert_eq!(plain, ["Home", "Documents", "Projects"]);
        assert_eq!(active, ["Home", "Documents", "Projects", "Current"]);
    }

    pub(super) async fn presentation(&mut self, chevron: &str) {
        let [plain, active] = self.0.trails().await;
        assert_eq!(plain.chevrons, [chevron; 2]);
        assert_eq!(active.chevrons, [chevron; 3]);
        for Section {
            heading,
            margins: (start, end),
            spaced,
            last_emphasized,
            plain_labels,
            ..
        } in [plain, active]
        {
            assert!(plain_labels, "Remove individual button frames in {heading}");
            assert!(
                start >= 0. && end >= 0. && (start - end).abs() <= 2.,
                "Center {heading} inside its example"
            );
            assert!(spaced, "Separate each pair in {heading} in reading order");
            assert!(
                last_emphasized,
                "Emphasize only the last level in {heading}"
            );
        }
    }
}
