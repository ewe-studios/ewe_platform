//! Check each Bubble example with the same actions in each delivery mode.
use super::{
    dsl::{Gallery, near},
    protocol::{BubblePage, Part::*},
};
impl<D: BubblePage> Gallery<'_, D> {
    pub async fn headings_and_descriptions(&mut self) {
        self.reads(Title, "Bubble").await;
        let headings = [
            (
                Description,
                "A styleable chat surface for text, rich content, and reactions.",
            ),
            (Heading(1), "Variants"),
            (
                Caption(1),
                "Semantic variants match the Base UI bubble treatments.",
            ),
            (Heading(2), "Alignment"),
            (Caption(2), "Use the same alignment value as Message."),
            (Heading(3), "Reactions"),
            (
                Caption(3),
                "Use action for integrated Button controls; child keeps emoji and arbitrary reactions composable.",
            ),
            (Heading(4), "Group"),
            (
                Caption(4),
                "Group consecutive bubbles using the shared spacing scale.",
            ),
            (Heading(5), "Links and buttons"),
            (
                Caption(5),
                "Compose external links and application actions inside a bubble.",
            ),
            (Heading(6), "Collapsible content"),
            (
                Caption(6),
                "Keep long responses readable with an explicit disclosure action.",
            ),
            (Heading(7), "Tooltip"),
            (
                Caption(7),
                "Label icon-only reaction controls with their concrete meaning.",
            ),
            (Heading(8), "Popover"),
            (
                Caption(8),
                "Use a semantic popover for contextual failure details.",
            ),
            (Heading(9), "Rich content"),
            (
                Caption(9),
                "Any GPUI element can be placed directly in the surface.",
            ),
            (Heading(10), "Custom style"),
            (
                Caption(10),
                "Caller refinements override the surface defaults.",
            ),
        ];
        let rows = self.ordered(&headings).await;
        let bodies: &[&[_]] = &[
            &[
                Variant(1),
                Variant(2),
                Variant(3),
                Variant(4),
                Variant(5),
                Variant(6),
                Variant(7),
            ],
            &[Incoming, Outgoing],
            &[Feedback, Like, Edges, Sparkle],
            &[Group(1), Group(2), Group(3), Group(4)],
            &[Guide, Documentation, Report, OpenReport],
            &[Review, Disclosure],
            &[Delivery, Read],
            &[Failure, Info],
            &[Preview, File, Metadata, Paragraph],
            &[Success],
        ];
        for (i, parts) in bodies.iter().enumerate() {
            let heading = rows[1 + 2 * i];
            let caption = rows[2 + 2 * i];
            near(heading.left, rows[1].left);
            near(caption.left, heading.left);
            for &part in *parts {
                let body = self.0.region(part).await;
                assert!(body.top >= caption.bottom, "{part:?} precedes its caption");
                if let Some(next) = rows.get(3 + 2 * i) {
                    assert!(body.bottom <= next.top, "{part:?} crosses the next heading");
                }
            }
        }
        for extra in [Heading(11), Caption(11), Variant(8), Group(5)] {
            self.absent(extra).await;
        }
    }

    pub async fn message_column_and_frames(&mut self) {
        for (index, start, end) in [
            (1, Some(Variant(1)), None),
            (2, Some(Incoming), Some(Outgoing)),
            (3, Some(Feedback), Some(Edges)),
            (4, Some(Group(1)), Some(Group(4))),
            (5, Some(Guide), None),
            (6, Some(Review), None),
            (7, None, Some(Delivery)),
            (8, Some(Failure), None),
            (9, Some(Paragraph), None),
            (10, Some(Success), None),
        ] {
            let anchor = start.or(end).unwrap();
            self.0.reveal(anchor).await;
            let item = self.visible(anchor).await;
            let heading = self.0.region(Heading(index)).await;
            let caption = self.0.region(Caption(index)).await;
            let frame = self
                .0
                .painted_boxes()
                .await
                .into_iter()
                .find(|b| {
                    (b.left - heading.left).abs() <= 1.
                        && b.top >= caption.bottom - 1.
                        && b.top <= item.top
                        && b.bottom >= item.bottom
                        && b.right >= item.right
                })
                .unwrap_or_else(|| panic!("Missing frame for section {index}"));
            near(frame.width(), 854.);
            let left = (frame.left + frame.right - 680.) / 2.;
            if let Some(part) = start {
                // The guide and review are text inside padded surfaces.
                let inset = if matches!(part, Guide | Review) {
                    13.
                } else {
                    0.
                };
                near(self.0.region(part).await.left, left + inset);
            }
            if let Some(part) = end {
                near(self.0.region(part).await.right, left + 680.);
            }
        }
    }

    pub async fn variant_sentences(&mut self) {
        let rows = self
            .ordered(&[
                (Variant(1), "A strong primary bubble."),
                (Variant(2), "The neutral secondary bubble."),
                (Variant(3), "A lower-emphasis muted bubble."),
                (Variant(4), "A softly tinted primary bubble."),
                (Variant(5), "A bordered bubble for rich content."),
                (Variant(6), "A failed action with its reason in text."),
                (
                    Variant(7),
                    "Ghost content is unframed and can use the full row width.",
                ),
            ])
            .await;
        for row in &rows[..6] {
            near(row.height(), 41.);
        }
        near(rows[6].height(), 23.);
        for pair in rows.windows(2) {
            near(pair[1].top - pair[0].bottom, 16.);
        }
        assert!(
            rows.iter().all(|r| (r.left - rows[0].left).abs() < 1.),
            "Each treatment starts at the same edge"
        );
    }
    pub async fn light_treatments(&mut self) {
        let primary = self.0.face(Variant(1)).await;
        let dark = primary.fill.expect("Primary has a dark fill");
        assert!(dark.gray() && dark.0 < 0.25 && primary.text.0 > 0.9 && primary.text.gray());
        let secondary = self
            .0
            .face(Variant(2))
            .await
            .fill
            .expect("Secondary has a fill");
        let muted = self
            .0
            .face(Variant(3))
            .await
            .fill
            .expect("Muted has a fill");
        let tint = self
            .0
            .face(Variant(4))
            .await
            .fill
            .expect("Tinted has a fill");
        for pale in [secondary, muted] {
            assert!(pale.gray() && pale.0 > 0.9 && pale.0 < 1. && pale.0 > tint.0);
        }
        assert!(tint.gray() && (0.8..0.91).contains(&tint.0));
        let outline = self.0.face(Variant(5)).await;
        assert!(
            outline
                .outline
                .is_some_and(|c| c.gray() && c.0 > 0.7 && c.0 < 1.)
        );
        assert_eq!(outline.widths, [1.; 4]);
        for i in 1..=6 {
            let surface = self.0.face(Variant(i)).await;
            assert!(surface.radius.iter().all(|r| *r > 0.));
            if (2..=5).contains(&i) {
                assert!(surface.text.gray() && surface.text.0 < 0.3);
            }
        }
        let error = self.0.face(Variant(6)).await;
        let pink = error.fill.expect("Destructive has a fill");
        assert!(pink.red() && pink.1 > 0.8 && error.text.red() && error.text.1 < pink.1);
        let ghost = self.0.face(Variant(7)).await;
        assert!(ghost.fill.is_none() && ghost.outline.is_none());
    }
    pub async fn attached_indicators(&mut self) {
        for (message, indicator, icon) in [
            (Delivery, Read, "circle-check.svg"),
            (Failure, Info, "info.svg"),
        ] {
            assert_eq!(self.0.icon(indicator).await.as_deref(), Some(icon));
            let row = self.0.region(message).await;
            let control = self.0.region(indicator).await;
            assert!(control.left > row.left + row.width() / 2. && control.right <= row.right);
            assert!(control.top <= row.bottom && control.bottom > row.bottom);
        }
        let delivery = self.0.region(Delivery).await;
        let failure = self.0.region(Failure).await;
        assert!(failure.right < delivery.left);
        self.message_treatment(Delivery, true).await;
        let error = self.0.face(Failure).await;
        assert!(error.text.red() && error.fill.is_some_and(|c| c.red() && c.1 > 0.8));
    }
    pub async fn incoming_precedes_outgoing(&mut self) {
        let rows = self
            .ordered(&[
                (Incoming, "Incoming message"),
                (Outgoing, "Outgoing message"),
            ])
            .await;
        near(rows[1].right - rows[0].left, 680.);
        near(rows[0].height(), 41.);
        near(rows[1].height(), 41.);
        near(rows[1].top - rows[0].bottom, 12.);
        self.message_treatment(Incoming, false).await;
        self.message_treatment(Outgoing, true).await;
    }
    pub async fn opposite_reaction_edges(&mut self) {
        self.fixed_counts().await;
        self.reads(Feedback, "This bubble has reaction feedback.")
            .await;
        self.reads(Edges, "Reactions can attach to any edge.").await;
        let feedback = self.0.region(Feedback).await;
        let like = self.0.region(Like).await;
        let edges = self.0.region(Edges).await;
        let sparkle = self.0.region(Sparkle).await;
        near(edges.right - feedback.left, 680.);
        near(edges.top - feedback.bottom, 32.);
        assert!(feedback.right < edges.left);
        assert!(self.0.face(Feedback).await.outline.is_some());
        self.message_treatment(Edges, true).await;
        assert!(like.left > feedback.left + feedback.width() / 2. && like.right <= feedback.right);
        assert!(like.top <= feedback.bottom && like.bottom > feedback.bottom);
        assert!(sparkle.left >= edges.left && sparkle.right < edges.left + edges.width() / 2.);
        assert!(sparkle.top < edges.top && sparkle.bottom >= edges.top);
    }
    pub async fn group_pairs(&mut self) {
        let rows = self
            .ordered(&[
                (Group(1), "Can you tell me what changed?"),
                (Group(2), "The registry route was stale."),
                (Group(3), "I removed the stale route."),
                (Group(4), "The updated registry is ready to review."),
            ])
            .await;
        assert!((rows[0].left - rows[1].left).abs() < 1.);
        assert!((rows[2].right - rows[3].right).abs() < 1.);
        assert!(rows[1].right < rows[2].left);
        near(rows[2].right - rows[0].left, 680.);
        for (pair, gap) in rows.windows(2).zip([8., 20., 8.]) {
            near(pair[1].top - pair[0].bottom, gap);
        }
        for (i, row) in rows.iter().enumerate() {
            near(row.height(), 41.);
            self.message_treatment(Group(i + 1), i >= 2).await;
        }
    }
    pub async fn like_by_pointer(&mut self) {
        self.fixed_counts().await;
        self.0.click(Like).await;
        self.fixed_counts().await;
    }
    pub async fn tab_keeps_reactions_unchanged(&mut self) {
        self.one_tab(Back, Like).await;
    }
    pub async fn tab_reaches_report(&mut self) {
        self.tab_keeps_reactions_unchanged().await;
        self.one_tab(Like, OpenReport).await;
        self.reads(OpenReport, "Open report").await;
    }
    pub async fn tab_reaches_disclosure(&mut self) {
        self.tab_reaches_report().await;
        self.one_tab(OpenReport, Disclosure).await;
        self.collapsed().await;
    }
    pub async fn tab_reaches_read_indicator(&mut self) {
        self.tab_reaches_disclosure().await;
        self.one_tab(Disclosure, Read).await;
        self.collapsed().await;
        self.reads(Delivery, "The updated registry route is live.")
            .await;
    }
    pub async fn tab_reaches_failure_control(&mut self) {
        self.tab_reaches_read_indicator().await;
        self.one_tab(Read, Info).await;
        self.closed().await;
    }
    pub async fn like_by_space(&mut self) {
        self.tab_keeps_reactions_unchanged().await;
        self.0.press("space").await;
        self.fixed_counts().await;
    }
    pub async fn like_hint(&mut self) {
        self.show_hint(Like, Feedback, "Like this message").await;
    }
    pub async fn leave_like(&mut self) {
        self.leave_hint(Like, Feedback, "Like this message").await;
        self.fixed_counts().await;
    }
    pub async fn leave_error_control(&mut self) {
        self.leave_hint(Info, Failure, "Show error details").await;
        self.closed().await;
    }
    pub async fn guide_destination(&mut self) {
        self.ordered(&[
            (Guide, "The implementation guide is available online."),
            (Documentation, "Open the component documentation"),
        ])
        .await;
        assert_eq!(self.0.destinations().await, Vec::<String>::new());
        self.0.click(Documentation).await;
        assert_eq!(self.0.destinations().await, ["https://gpui-kit.com/"]);
    }
    pub async fn report_has_no_action(&mut self) {
        let report = self.0.region(Report).await;
        let action = self.0.region(OpenReport).await;
        assert!(
            report.right < action.left && report.top < action.bottom && action.top < report.bottom
        );
        self.reads(Report, "The generated report is ready.").await;
        self.reads(OpenReport, "Open report").await;
        self.0.reveal(OpenReport).await;
        let before = self.0.region(Heading(6)).await;
        self.0.click(OpenReport).await;
        near(self.0.region(Heading(6)).await.top, before.top);
        self.reads(Title, "Bubble").await;
        assert_eq!(self.0.destinations().await, Vec::<String>::new());
        self.reads(Report, "The generated report is ready.").await;
        self.reads(OpenReport, "Open report").await;
    }
    pub async fn expand_review(&mut self) {
        self.collapsed().await;
        let review = self.0.region(Review).await;
        let button = self.0.region(Disclosure).await;
        assert!(button.top >= review.bottom);
        near(
            f32::midpoint(button.left, button.right),
            f32::midpoint(review.left, review.right),
        );
        assert_eq!(
            self.0.icon(Disclosure).await.as_deref(),
            Some("chevrons-up-down.svg")
        );
        self.0.click(Disclosure).await;
        assert_eq!(
            self.0.icon(Disclosure).await.as_deref(),
            Some("chevrons-up-down.svg")
        );
        self.ordered(&[
            (
                Review,
                "The accessibility review found two focus states that need more contrast.",
            ),
            (
                FocusRings,
                "Dialog and sheet controls already keep their focus rings visible.",
            ),
            (
                MenuAdvice,
                "Update the menu focus token separately from its pointer hover state.",
            ),
            (Disclosure, "Show less"),
        ])
        .await;
    }
    pub async fn collapse_review(&mut self) {
        self.expand_review().await;
        self.0.click(Disclosure).await;
        self.collapsed().await;
        self.group_pairs().await;
    }
    pub async fn read_time(&mut self) {
        self.reads(Delivery, "The updated registry route is live.")
            .await;
        self.show_hint(Read, Delivery, "Read today at 4:32 PM")
            .await;
    }
    pub async fn leave_read_indicator(&mut self) {
        self.leave_hint(Read, Delivery, "Read today at 4:32 PM")
            .await;
        self.reads(Delivery, "The updated registry route is live.")
            .await;
    }
    pub async fn error_hint(&mut self) {
        self.show_hint(Info, Failure, "Show error details").await;
    }
    pub async fn open_failure(&mut self) {
        self.closed().await;
        self.0.reveal(Info).await;
        let before = self.0.painted_boxes().await;
        self.0.click(Info).await;
        self.details().await;
        let trigger = self.0.region(Info).await;
        let title = self.0.region(ErrorTitle).await;
        let reason = self.0.region(ErrorReason).await;
        assert!(title.left < trigger.right + 256. && title.right > trigger.left - 256.);
        assert!(
            title.top < trigger.bottom + title.height() * 2.
                && reason.bottom > trigger.top - reason.height() * 2.
        );
        near(reason.top - title.bottom, 8.);
        let popup = self
            .0
            .painted_boxes()
            .await
            .into_iter()
            .find(|b| {
                (b.width() - 254.).abs() <= 1.
                    && b.left <= title.left
                    && b.right >= title.right
                    && b.left <= reason.left
                    && b.right >= reason.right
                    && b.top <= title.top
                    && b.bottom >= reason.bottom
                    && !before.iter().any(|old| {
                        (old.left - b.left).abs() < 1.
                            && (old.top - b.top).abs() < 1.
                            && (old.width() - b.width()).abs() < 1.
                    })
            })
            .expect("Open a separate 254-pixel failure surface");
        assert!(popup.left < trigger.right && popup.right > trigger.left);
    }
    pub async fn escape_failure(&mut self) {
        self.open_failure().await;
        self.0.press("escape").await;
        self.closed().await;
        assert!(self.0.focused(Info).await);
    }
    pub async fn outside_failure(&mut self) {
        self.open_failure().await;
        self.0.click(Heading(8)).await;
        self.closed().await;
    }
    pub async fn rich_content(&mut self) {
        self.0.short_window().await;
        self.0.reveal(Failure).await;
        self.visible(Failure).await;
        let before = self.0.region(Paragraph).await;
        assert!(before.bottom > self.0.region(Viewport).await.bottom);
        self.0.reveal(Paragraph).await;
        assert!(self.0.region(Paragraph).await.top < before.top);
        for part in [Tile, Preview, File, Metadata, Paragraph] {
            self.visible(part).await;
        }
        let paragraph = concat!(
            "A longer message wraps naturally within the bubble's available width, ",
            "preserving the shared text scale, comfortable reading rhythm, and leading alignment."
        );
        let rows = self
            .ordered(&[
                (File, "design-notes.pdf"),
                (Metadata, "2.4 MB · PDF"),
                (Paragraph, paragraph),
            ])
            .await;
        let preview = self.0.region(Preview).await;
        let surface = self.0.region(Tile).await;
        let backgrounds = self.0.backgrounds().await;
        let (tile, color) = backgrounds
            .iter()
            .find(|(b, _)| {
                (b.left - rows[2].left).abs() <= 1.
                    && (b.height() - 60.).abs() <= 1.
                    && b.top <= preview.top
                    && b.bottom >= preview.bottom
                    && b.right >= rows[0].right
            })
            .unwrap_or_else(|| panic!("Paint the full file tile {surface:?} with preview {preview:?} and rows {rows:?}"));
        near(tile.width(), 190.);
        near(rows[2].top - tile.bottom, 12.);
        assert!(color.gray() && color.0 < 0.2);
        assert!(
            backgrounds
                .iter()
                .any(|(b, c)| (b.left - preview.left).abs() <= 1.
                    && (b.top - preview.top).abs() <= 1.
                    && (b.width() - 40.).abs() <= 1.
                    && (b.height() - 40.).abs() <= 1.
                    && c.gray()
                    && c.0 > color.0
                    && c.0 < 0.5)
        );
        near(preview.width(), 40.);
        near(preview.height(), 40.);
        near(rows[0].left - preview.right, 12.);
        near(preview.left - rows[2].left, 13.);
        near(rows[2].top - preview.bottom, 22.);
        near(rows[2].width(), 544.);
        near(rows[2].height(), 87.);
        self.message_treatment(Paragraph, false).await;
        assert!(
            preview.right < rows[0].left
                && preview.top < rows[0].bottom
                && preview.bottom > rows[1].top
        );
        assert!((rows[0].left - rows[1].left).abs() < 1.);
        assert!(
            rows[2].height() > rows[0].height() * 1.5,
            "The paragraph wraps"
        );
    }
    pub async fn custom_style(&mut self) {
        let success = self.0.face(Success).await;
        let fill = success
            .fill
            .expect("The custom message has a pale green background");
        let border = success
            .outline
            .expect("The custom message has a green edge");
        assert!(fill.green() && border.green() && success.text.green());
        assert!(fill.0 > border.0 && border.0 > success.text.0);
        assert_eq!(success.widths, [1.; 4]);
        let normal = self.0.face(Variant(1)).await;
        for (corner, ordinary) in success.radius.iter().zip(normal.radius) {
            assert!(*corner > 0. && *corner < ordinary);
        }

        self.ordered(&[
            (Heading(10), "Custom style"),
            (
                Caption(10),
                "Caller refinements override the surface defaults.",
            ),
            (Success, "Custom semantic color"),
        ])
        .await;
    }
}
