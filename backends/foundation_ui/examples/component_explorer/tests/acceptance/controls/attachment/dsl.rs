use super::protocol::{Gallery, Rect};
pub(super) struct Steps<G>(pub G);
pub(super) const ROW: [&str; 8] = [
    "composer-image",
    "composer-image-uploading",
    "composer-image-failed",
    "composer-image-rejected",
    "composer-file",
    "composer-file-uploading",
    "composer-file-failed",
    "composer-file-rejected",
];
pub(super) const PDF: &str = "Q3 statement.pdf";
pub(super) const NETWORK: &str = "Network error · Click to retry";
pub(super) const SIZES: [(&str, &str, &str); 4] = [
    ("size-large", "large.pdf", "Large · PDF · 3.1 MB"),
    ("size-medium", "medium.pdf", "Medium · PDF · 2.4 MB"),
    ("size-small", "small.csv", "Small · CSV · 840 KB"),
    ("size-xsmall", "xsmall.txt", "XSmall · TXT · 4 KB"),
];

impl<G: Gallery> Steps<G> {
    pub fn bounds(&self, k: &str) -> Rect {
        let b = self.0.rect(k).unwrap_or_else(|| panic!("Measure {k}"));
        assert!(b.w > 0. && b.h > 0., "Empty {k}");
        b
    }
    pub fn absent(&mut self, k: &str) {
        assert!(
            self.0.rect(k).is_none() && self.0.text(k).is_none() && self.0.image(k).is_none(),
            "Unexpected {k}"
        );
    }
    pub fn text(&mut self, k: &str, v: &str) -> Rect {
        assert_eq!(self.0.text(k).as_deref(), Some(v), "{k}");
        self.bounds(k)
    }
    pub fn icon(&self, k: &str, v: &str) -> Rect {
        assert_eq!(self.0.image(k).as_deref(), Some(v), "{k}");
        self.bounds(k)
    }
    pub fn metadata(&mut self, k: &str, title: &str, detail: &str) {
        let card = self.bounds(k);
        let a = self.text(&format!("{k}-title"), title);
        let b = self.text(&format!("{k}-description"), detail);
        assert!(
            card.contains(a) && card.contains(b) && a.bottom() <= b.y && (a.x - b.x).abs() < 1.,
            "Stack metadata inside {k}"
        );
    }
    pub fn reveal(&mut self, k: &str) {
        let viewport = self.bounds("viewport");
        while self.bounds(k).bottom() > viewport.bottom() {
            let y = self.bounds(k).y;
            self.0.scroll("viewport", false);
            assert!(self.bounds(k).y < y, "Scroll to {k}");
        }
        assert!(viewport.contains(self.bounds(k)), "Read {k} in viewport");
    }
    pub fn end_of_row(&mut self) {
        let frame = self.bounds("composer-row");
        let x = self.bounds(ROW[7]).x;
        while self.bounds(ROW[7]).right() + 6. > frame.right() {
            let previous = self.bounds(ROW[7]).x;
            self.0.scroll("composer-row", true);
            assert!(self.bounds(ROW[7]).x < previous, "Scroll to the final chip");
        }
        let last = self.bounds(ROW[7]);
        assert!(
            last.x < x && frame.contains(last),
            "Scroll {frame:?} from x={x} to expose {last:?}"
        );
    }
    pub fn row(&mut self) {
        let mut right = self.bounds(ROW[0]).x;
        let y = self.bounds(ROW[0]).y;
        for (i, k) in ROW.iter().enumerate() {
            let b = self.bounds(k);
            if i > 0 {
                assert!(
                    (b.x - right - 18.).abs() <= 1.,
                    "Twelve pixels plus remove overhang before {k}"
                );
            }
            assert!((b.y - y).abs() < 1. && b.x >= right && (b.h - 56.).abs() <= 1.);
            assert!((b.w - if i < 4 { 56. } else { 232. }).abs() <= 1.);
            right = b.right();
            if i < 4 {
                self.icon(&format!("{k}-media"), "sdk.svg");
            }
        }
        self.icon("composer-file-icon", "file-text.svg");
        self.metadata(ROW[4], PDF, "PDF · 1.2 MB");
        self.metadata(ROW[5], PDF, "Uploading · 62%");
        self.metadata(ROW[6], PDF, "Upload failed");
        self.metadata(
            ROW[7],
            "accessibility-review-and-keyboard-navigation-findings.xlsx",
            "Exceeds 20 MB limit",
        );
        self.progress();
        for k in [ROW[3], ROW[7]] {
            self.rejected(k);
        }
        self.icon("composer-image-failed-retry-icon", "refresh-cw.svg");
        self.icon("composer-file-failed-retry-icon", "refresh-cw.svg");
        self.text("composer-file-failed-retry-link", "Retry");
    }
    pub fn progress(&mut self) {
        for k in [ROW[1], ROW[5]] {
            let b = self.bounds(k);
            let ring = self.bounds(&format!("{k}-ring"));
            assert!((ring.w - 20.).abs() <= 1. && (ring.h - 20.).abs() <= 1. && b.contains(ring));
            let center_x = if k == ROW[1] {
                b.x + b.w / 2.
            } else {
                b.x + 1. + 8. + 38. / 2.
            };
            assert!(
                (ring.x + ring.w / 2. - center_x).abs() <= 1.
                    && (ring.y + ring.h / 2. - b.y - b.h / 2.).abs() <= 1.,
                "Center the ring in {k} media"
            );
            assert_eq!(self.0.value(&format!("{k}-ring")).as_deref(), Some("62"));
            if k == ROW[1] {
                self.absent("composer-image-uploading-bar");
                continue;
            }
            let bar = self.bounds(&format!("{k}-bar"));
            assert!(
                (bar.h - 2.).abs() <= 0.5
                    && (bar.w / b.w - 0.62).abs() < 0.02
                    && (bar.bottom() - b.bottom()).abs() <= 2.
            );
        }
    }
    pub fn hover_card(&mut self, k: &str) {
        if ROW.contains(&k) {
            let row = self.bounds("composer-row");
            while self.bounds(k).right() + 6. > row.right() {
                let x = self.bounds(k).x;
                self.0.scroll("composer-row", true);
                assert!(self.bounds(k).x < x, "Scroll to {k}");
            }
            assert!(row.contains(self.bounds(k)), "Expose {k} before hover");
        }
        assert!(
            self.bounds("viewport").contains(self.bounds(k)),
            "Expose {k} {:?} in {:?} with row {:?}",
            self.bounds(k),
            self.bounds("viewport"),
            self.bounds("composer-row")
        );
        self.0.hover("title");
        self.no_remove(k);
        self.0.hover(k);
    }
    pub fn no_remove(&mut self, k: &str) {
        self.absent(&format!("{k}-remove"));
        self.absent(&format!("{k}-remove-icon"));
    }
    pub fn rejected(&mut self, k: &str) {
        self.icon(&format!("{k}-icon"), "ban.svg");
        for suffix in ["retry", "retry-icon", "retry-link"] {
            self.absent(&format!("{k}-{suffix}"));
        }
    }
    pub fn hover(&mut self, k: &str, tip: &str) {
        let tooltip = format!("{k}-tooltip");
        self.0.hover("title");
        self.absent(&tooltip);
        self.0.hover(k);
        self.text(&tooltip, tip);
        self.close(k);
    }
    pub fn close(&self, k: &str) {
        let card = self.bounds(k);
        let close = self.bounds(&format!("{k}-remove"));
        let cross = self.icon(&format!("{k}-remove-icon"), "close.svg");
        assert!((close.h - 20.).abs() < 1. && (cross.h - 10.).abs() < 1.);
        assert!(
            (close.right() - card.right() - 6.).abs() <= 1. && (card.y - close.y - 6.).abs() <= 1.
        );
        assert!((cross.x - close.x - 5.).abs() <= 1. && (cross.y - close.y - 5.).abs() <= 1.);
        assert!(close.contains(cross) && (close.w - 20.).abs() < 1. && (cross.w - 10.).abs() < 1.);
        assert!(
            close.x < card.right()
                && close.right() > card.right()
                && close.y < card.y
                && close.bottom() > card.y
        );
    }
    pub fn notify(&mut self, key: &str, message: &str) {
        self.absent("notification");
        self.0.click(key);
        let notice = self.text("notification", message);
        let viewport = self.bounds("viewport");
        assert!(
            notice.x >= 0.
                && notice.y >= 0.
                && notice.right() <= viewport.right()
                && notice.bottom() <= viewport.bottom(),
            "Read the notification in the window: {notice:?}"
        );
        self.absent("notification-2");
    }
}
