use super::{dsl::*, protocol::Gallery};
impl<G: Gallery> Steps<G> {
    pub fn open_attachment(&mut self) {
        self.text("title", "Attachment");
        self.text("composer-title", "Composer");
        self.row();
        self.end_of_row();
        for k in ["file", "complete-retry", "reset", "draft"] {
            self.absent(k);
        }
    }
    pub fn retry_photo(&mut self) {
        self.hover(ROW[2], NETWORK);
        self.notify("composer-image-failed-retry", "Retrying photo.png…");
        self.row();
    }
    pub fn retry_statement(&mut self) {
        self.end_of_row();
        self.hover(ROW[6], NETWORK);
        self.notify(
            "composer-file-failed-retry-link",
            "Retrying Q3 statement.pdf…",
        );
        self.row();
    }
    pub fn inspect_size_error(&mut self) {
        self.hover(ROW[3], "Image exceeds 20 MB limit · Remove to send");
        self.rejected(ROW[3]);
        self.0.click(ROW[3]);
        self.absent("notification");
    }
    pub fn read_lifecycle(&mut self) {
        let mut bottom = self.text("lifecycle-title", "Lifecycle").bottom();
        let frame = self.bounds("lifecycle-frame");
        let center = frame.x + frame.w / 2.;
        for (key, title, detail) in [
            ("lifecycle-pending", "meeting-notes.pdf", "Ready to upload"),
            ("lifecycle-uploading", "design-assets.zip", "Uploading"),
            (
                "lifecycle-processing",
                "transcript.pdf",
                "Processing document",
            ),
            (
                "lifecycle-complete",
                "published-report.pdf",
                "Uploaded · 1.8 MB",
            ),
        ] {
            self.metadata(key, title, detail);
            let b = self.bounds(key);
            assert!(b.y > bottom && (b.w - 232.).abs() <= 1. && (b.h - 56.).abs() <= 1.);
            // Kit reserves the trailing and top overhang only for removable cards.
            let overhang = if matches!(key, "lifecycle-pending" | "lifecycle-uploading") {
                6.
            } else {
                0.
            };
            assert!(
                (b.x + f32::midpoint(b.w, overhang) - center).abs() <= 1.,
                "Center {key} inside Lifecycle"
            );
            assert!(frame.contains(b), "Keep {key} inside Lifecycle");
            if key != "lifecycle-pending" {
                assert!(
                    (b.y - overhang - bottom - 12.).abs() <= 1.,
                    "Wrapper gap before {key}"
                );
            }
            bottom = b.bottom();
            self.absent(&format!("{key}-retry"));
        }
        self.icon("lifecycle-pending-icon", "file-text.svg");
    }
    pub fn choose_open(&mut self) {
        self.reveal("preview-card");
        self.text("preview-card-open", "Open");
        self.notify("preview-card-open", "Opened sdk-preview.svg");
    }
    pub fn read_sizes(&mut self) {
        self.reveal("size-xsmall");
        let mut last: Option<(f32, f32, f32)> = None;
        for ((k, title, _), (w, h, m, g)) in SIZES.into_iter().zip([
            (272., 64., 44., 24.),
            (232., 56., 38., 20.),
            (200., 48., 32., 16.),
            (176., 40., 28., 14.),
        ]) {
            let b = self.bounds(k);
            let media = self.bounds(&format!("{k}-media"));
            let icon = self.icon(&format!("{k}-icon"), "file-text.svg");
            let label = self.text(&format!("{k}-title"), title);
            for (part, width, height) in [(b, w, h), (media, m, m), (icon, g, g)] {
                assert!(
                    (part.w - width).abs() <= 1. && (part.h - height).abs() <= 1.,
                    "{k} {part:?}"
                );
            }
            assert!(b.contains(media) && media.contains(icon) && media.right() < label.x);
            if let Some((bottom, center, height)) = last {
                let offset: f32 = b.x + b.w / 2. - center;
                assert!((b.y - bottom - 18.).abs() <= 1. && offset.abs() <= 1. && label.h < height);
            }
            last = Some((b.bottom(), b.x + b.w / 2., label.h));
        }
    }
    pub fn custom_style(&mut self) {
        self.reveal("custom-preview");
        self.metadata("custom-file", "custom-theme.json", "JSON · 16 KB");
        self.icon("custom-file-icon", "file-text.svg");
        let file = self.bounds("custom-file");
        let tile = self.bounds("custom-preview");
        let row = self.bounds("composer-row");
        assert!(
            (file.w - row.w).abs() <= 1. && (file.h - 56.).abs() <= 1.,
            "Stretch {file:?} to match {row:?}"
        );
        assert!(
            (tile.y - file.bottom() - 12.).abs() <= 1.
                && (tile.w - 56.).abs() <= 1.
                && (tile.h - 56.).abs() <= 1.
        );
        self.0.hover("custom-file");
        self.absent("custom-file-remove");
        let primary = self.0.color("custom-file-title");
        assert_eq!(self.0.color("custom-file-icon"), primary);
        assert_ne!(self.0.color("custom-file-description"), primary);
        self.icon("custom-preview-media", "sdk.svg");
    }
    pub fn complete_row(&mut self) {
        self.row();
        let frame = self.bounds("composer-row");
        let first = self.bounds(ROW[0]);
        let last = self.bounds(ROW[7]);
        assert!(
            frame.contains(first) && last.right() > frame.right(),
            "Show {first:?} and clip {last:?} in {frame:?}"
        );
        self.end_of_row();
        assert!(self.bounds(ROW[0]).x < frame.x);
        self.row();
    }
    pub fn third_image(&mut self) {
        self.absent("composer-image-failed-remove");
        self.hover(ROW[2], NETWORK);
        let retry = self.icon("composer-image-failed-retry-icon", "refresh-cw.svg");
        assert!(
            self.bounds(ROW[2]).contains(retry)
                && retry.right() < self.bounds("composer-image-failed-remove").x
        );
    }
    pub fn fourth_image(&mut self) {
        self.hover(ROW[3], "Image exceeds 20 MB limit · Remove to send");
        self.rejected(ROW[3]);
    }
    pub fn spreadsheet(&mut self) {
        self.end_of_row();
        self.hover(ROW[7], "Max file size is 20 MB · Remove to send");
        self.rejected(ROW[7]);
    }
    pub fn remove_image(&mut self) {
        self.row();
        self.0.hover(ROW[0]);
        self.close(ROW[0]);
        self.0.click("composer-image-remove");
        self.row();
        self.absent("notification");
    }
    pub fn compare_progress(&mut self) {
        for key in ["lifecycle-uploading", "lifecycle-processing"] {
            self.icon(&format!("{key}-icon"), "loader.svg");
            self.absent(&format!("{key}-ring"));
            self.absent(&format!("{key}-bar"));
        }
        self.metadata("lifecycle-uploading", "design-assets.zip", "Uploading");
        self.icon("lifecycle-complete-icon", "circle-check.svg");
        let key = "lifecycle-processing-title";
        self.text(key, "transcript.pdf");
        self.reveal(key);
        // The sweep starts outside the title. Sample it after it enters the 2000 ms cycle.
        for _ in 0..4 {
            self.0.advance();
        }
        let before = self.0.paint(key);
        assert!(!before.is_empty(), "Paint the transcript highlight");
        self.0.advance();
        assert_ne!(before, self.0.paint(key), "The transcript highlight moves");
    }
    pub fn preview_metadata(&mut self) {
        self.reveal("preview-card");
        self.metadata("preview-card", "sdk-preview.svg", "SVG · 1280 × 720");
        self.0.hover("preview-card");
        self.absent("preview-card-remove");
        let b = self.bounds("preview-card");
        let media = self.icon("preview-card-media", "sdk.svg");
        let action = self.text("preview-card-open", "Open");
        assert!(
            (b.w - 120.).abs() <= 1.
                && b.contains(media)
                && media.bottom() < self.bounds("preview-card-title").y
        );
        assert!(
            (b.right() - action.right() - 12.).abs() <= 1.
                && (action.y - b.y - 12.).abs() <= 1.
                && media.contains(action)
        );
    }
    pub fn click_preview(&mut self) {
        self.reveal("preview-card");
        let b = self.bounds("preview-card-media");
        assert!(self.bounds("preview-card-open").bottom() < b.y + b.h / 2.);
        self.notify("preview-card-media", "Opening sdk-preview.svg…");
    }
    pub fn play_overlay(&mut self) {
        self.reveal("custom-preview");
        let media = self.icon("custom-preview-media", "sdk.svg");
        let play = self.icon("custom-preview-overlay", "play.svg");
        let file = self.bounds("custom-file");
        assert!(file.bottom() < media.y && media.contains(play));
        assert!((file.x + file.w / 2. - media.x - media.w / 2.).abs() <= 1.);
        assert!(
            (play.x + play.w / 2. - media.x - media.w / 2.).abs() <= 1.
                && (play.y + play.h / 2. - media.y - media.h / 2.).abs() <= 1.
        );
    }
    pub fn failed_statement(&mut self) {
        self.end_of_row();
        self.metadata(ROW[6], PDF, "Upload failed");
        self.hover(ROW[6], NETWORK);
        self.text("composer-file-failed-retry-link", "Retry");
    }
    pub fn size_metadata(&mut self) {
        self.reveal("size-xsmall");
        for (k, title, detail) in SIZES {
            self.metadata(k, title, detail);
        }
    }
    pub fn reveal_remove(&mut self, k: &str) {
        self.hover_card(k);
        self.close(k);
    }
    pub fn leave_card(&mut self, k: &str) {
        self.reveal_remove(k);
        self.0.hover("title");
        self.no_remove(k);
    }
    pub fn without_removal(&mut self, k: &str) {
        self.hover_card(k);
        self.no_remove(k);
    }
    pub fn upload_rings(&mut self) {
        self.progress();
        for k in [ROW[0], ROW[2], ROW[3], ROW[4], ROW[6], ROW[7]] {
            self.absent(&format!("{k}-ring"));
            self.absent(&format!("{k}-bar"));
        }
    }
    pub fn page_description(&mut self) {
        self.text(
            "description",
            "Composable file and media attachments with lifecycle states and actions.",
        );
    }

    pub fn headings(&mut self) {
        let title = self.text("title", "Attachment");
        let caption = self.bounds("description");
        assert!(title.y >= 0. && title.bottom() <= caption.y && (title.x - caption.x).abs() <= 1.);
        let mut bottom = caption.bottom();
        let sections = [
            (
                "composer-",
                "Composer",
                "Image tiles and file chips in a scrolling row, with the built-in remove, retry, progress and tooltip controls. Hover a card for its remove control.",
            ),
            (
                "lifecycle-",
                "Lifecycle",
                "The states the composer row does not show: pending, an upload without a known percentage, processing with a custom shimmer, and a completed file.",
            ),
            (
                "preview-",
                "Preview card",
                "A vertical card puts the preview above the metadata; actions sit over its upper trailing corner and stay clickable above the whole-card click.",
            ),
            (
                "sizes-",
                "Sizes",
                "One geometry scale per named size: card, media box and type move together.",
            ),
            (
                "custom-",
                "Custom style",
                "Every public part takes style refinements, and an overlay is painted above the preview and any status scrim.",
            ),
        ];
        for (key, title, description) in sections {
            let a = self.text(&format!("{key}title"), title);
            let b = self.text(&format!("{key}description"), description);
            assert!(a.y >= bottom && a.bottom() <= b.y && (a.x - b.x).abs() <= 1.);
            bottom = b.bottom();
        }
    }
}
