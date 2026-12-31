use super::{
    dsl::HoverCard,
    protocol::{HoverCardPanel, Input::*},
};

const ALL_CARDS: [&str; 11] = [
    "hc-default-card",
    "hc-rich-card",
    "hc-long-card",
    "hc-fast-card",
    "hc-slow-card",
    "hc-pos-card-top-left",
    "hc-pos-card-top-center",
    "hc-pos-card-top-right",
    "hc-pos-card-bottom-left",
    "hc-pos-card-bottom-center",
    "hc-pos-card-bottom-right",
];

pub(super) struct HoverCardSpec<'a, D> {
    card: HoverCard<'a, D>,
}

impl<'a, D: HoverCardPanel> HoverCardSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            card: HoverCard::new(panel),
        }
    }

    pub(super) async fn open_hover_card(&mut self) {
        self.card.given(&[OpenHoverCard]).await;
        let mut prev_top = 0.0_f32;
        for index in 1..=5 {
            let rect = self
                .card
                .then_bounds(&format!("hover-card-heading-{index}"))
                .await;
            assert!(rect.top > prev_top);
            prev_top = rect.top;
        }
        for id in ALL_CARDS {
            self.card.then_present(id, false).await;
        }
    }

    pub(super) async fn hover_over_hover_over_me(&mut self) {
        self.card.given(&[OpenHoverCard]).await;
        let page_before = self.card.then_scroll_offset("panel-detail-scroll").await;
        self.card.when(Hover("hc-default-trigger")).await;
        self.card.when(AdvanceMs(599)).await;
        self.card.then_present("hc-default-card", false).await;
        self.card.when(AdvanceMs(1)).await;
        self.card.then_present("hc-default-card", true).await;
        self.card
            .then_text("hc-default-title", "This is a hover card")
            .await;
        self.card
            .then_text(
                "hc-default-body",
                "You can display rich content when hovering over a trigger element.",
            )
            .await;
        let title_bounds = self.card.then_bounds("hc-default-title").await;
        assert!((title_bounds.width - 450.0).abs() <= 2.0);
        let page_after = self.card.then_scroll_offset("panel-detail-scroll").await;
        assert!((page_before - page_after).abs() <= 0.5);

        // Moving into card keeps it open beyond close delay.
        self.card.when(Hover("hc-default-card")).await;
        self.card.when(AdvanceMs(301)).await;
        self.card.then_present("hc-default-card", true).await;

        // Leaving both stays open at 299ms and closes at 300ms.
        self.card.when(HoverAway).await;
        self.card.when(AdvanceMs(299)).await;
        self.card.then_present("hc-default-card", true).await;
        self.card.when(AdvanceMs(1)).await;
        self.card.then_present("hc-default-card", false).await;
    }

    pub(super) async fn hover_over_huacnlee(&mut self) {
        self.card.given(&[OpenHoverCard]).await;
        for plain in ["hc-rich-prefix", "hc-rich-suffix"] {
            self.card.when(Hover(plain)).await;
            self.card.when(AdvanceMs(601)).await;
            self.card.then_present("hc-rich-card", false).await;
        }
        self.card.when(Hover("hc-rich-trigger")).await;
        self.card.when(AdvanceMs(600)).await;
        self.card.then_present("hc-rich-card", true).await;
        self.card
            .then_image_ends_with("hc-rich-avatar", "avatar-jason.png")
            .await;
        self.card.then_text("hc-rich-name", "Jason Lee").await;
        self.card.then_text("hc-rich-handle", "@huacnlee").await;
        self.card
            .then_text("hc-rich-bio", "The author of GPUI Component.")
            .await;

        let open_bounds = self.card.then_bounds("hc-rich-card").await;
        self.card.when(Hover("hc-rich-card")).await;
        self.card.when(AdvanceMs(301)).await;
        self.card.then_present("hc-rich-card", true).await;
        let kept_bounds = self.card.then_bounds("hc-rich-card").await;
        assert!((open_bounds.left - kept_bounds.left).abs() <= 1.0);
        assert!((open_bounds.top - kept_bounds.top).abs() <= 1.0);
        assert!((open_bounds.width - kept_bounds.width).abs() <= 1.0);
        assert!((open_bounds.height - kept_bounds.height).abs() <= 1.0);
    }

    pub(super) async fn scroll_inside_the_long_card(&mut self) {
        self.card
            .given(&[OpenHoverCard, Hover("hc-long-trigger"), AdvanceMs(600)])
            .await;
        self.card.then_present("hc-long-card", true).await;
        let page_before = self.card.then_scroll_offset("panel-detail-scroll").await;
        let scroll_before = self.card.then_bounds("hover-card-scroll").await;
        assert!((scroll_before.width - 440.0).abs() <= 2.0);
        assert!((scroll_before.height - 180.0).abs() <= 2.0);

        self.card
            .when(ScrollInside("hover-card-scroll", -240.0))
            .await;
        let scroll_after = self.card.then_bounds("hover-card-scroll").await;
        assert!((scroll_before.width - scroll_after.width).abs() <= 1.0);
        assert!((scroll_before.height - scroll_after.height).abs() <= 1.0);

        let link = self.card.then_bounds("hover-card-api-link").await;
        assert!(
            link.bottom() <= scroll_after.bottom() + 1.0 && link.top >= scroll_after.top - 1.0,
            "API reference not scrolled into card area: link={link:?}, box={scroll_after:?}"
        );
        self.card.then_text("hc-long-see", "See").await;
        self.card
            .then_text("hover-card-api-link", "API reference")
            .await;
        let sig = self.card.then_bounds("hc-long-sig").await;
        assert!(sig.bottom() <= scroll_after.top + 1.0);
        let page_after = self.card.then_scroll_offset("panel-detail-scroll").await;
        assert!((page_before - page_after).abs() <= 0.5);
    }

    pub(super) async fn timing_delays_and_cancellation(&mut self) {
        self.card.given(&[OpenHoverCard]).await;
        let fast = self.card.then_bounds("hc-fast-trigger").await;
        let slow = self.card.then_bounds("hc-slow-trigger").await;
        assert!(fast.right() <= slow.left);

        // Fast trigger opens at 200ms and closes 100ms after leaving.
        self.card.when(Hover("hc-fast-trigger")).await;
        self.card.when(AdvanceMs(200)).await;
        self.card
            .then_text("hc-fast-text", "This hover card opens after 200ms")
            .await;
        self.card.when(HoverAway).await;
        self.card.when(AdvanceMs(99)).await;
        self.card.then_present("hc-fast-card", true).await;
        self.card.when(AdvanceMs(1)).await;
        self.card.then_present("hc-fast-card", false).await;

        // Leaving slow trigger after 300ms cancels opening through 1000ms.
        self.card.when(Hover("hc-slow-trigger")).await;
        self.card.when(AdvanceMs(300)).await;
        self.card.when(HoverAway).await;
        self.card.when(AdvanceMs(800)).await;
        self.card.then_present("hc-slow-card", false).await;

        // Holding for 1000ms opens slow trigger and leaving for 500ms closes it.
        self.card.when(Hover("hc-slow-trigger")).await;
        self.card.when(AdvanceMs(1000)).await;
        self.card
            .then_text("hc-slow-text", "This hover card opens after 1000ms")
            .await;
        self.card.when(HoverAway).await;
        self.card.when(AdvanceMs(499)).await;
        self.card.then_present("hc-slow-card", true).await;
        self.card.when(AdvanceMs(1)).await;
        self.card.then_present("hc-slow-card", false).await;
    }

    pub(super) async fn position_anchors_and_gap(&mut self) {
        self.card.given(&[OpenHoverCard]).await;
        let tl = self.card.then_bounds("hc-pos-top-left").await;
        let tc = self.card.then_bounds("hc-pos-top-center").await;
        let tr = self.card.then_bounds("hc-pos-top-right").await;
        let bl = self.card.then_bounds("hc-pos-bottom-left").await;
        let bc = self.card.then_bounds("hc-pos-bottom-center").await;
        let br = self.card.then_bounds("hc-pos-bottom-right").await;
        assert!((tl.top - tc.top).abs() <= 1.0 && (tc.top - tr.top).abs() <= 1.0);
        assert!(tl.right() < tc.left && tc.right() < tr.left);
        assert!((bl.top - bc.top).abs() <= 1.0 && (bc.top - br.top).abs() <= 1.0);
        assert!(bl.right() < bc.left && bc.right() < br.left);
        assert!(tl.bottom() < bl.top);

        let top_cases = [
            (
                "hc-pos-top-left",
                "hc-pos-card-top-left",
                "hc-pos-text-top-left",
                "Positioned at Top Left",
                -1,
            ),
            (
                "hc-pos-top-center",
                "hc-pos-card-top-center",
                "hc-pos-text-top-center",
                "Positioned at Top Center",
                0,
            ),
            (
                "hc-pos-top-right",
                "hc-pos-card-top-right",
                "hc-pos-text-top-right",
                "Positioned at Top Right",
                1,
            ),
        ];
        for (trig_id, card_id, text_id, label, align) in top_cases {
            self.card.when(Hover(trig_id)).await;
            self.card.when(AdvanceMs(600)).await;
            self.card.then_text(text_id, label).await;
            let trig = self.card.then_bounds(trig_id).await;
            let card = self.card.then_bounds(card_id).await;
            assert!(((card.top - trig.bottom()) - 4.0).abs() <= 2.0, "{card_id}");
            match align {
                -1 => assert!((card.left - trig.left).abs() <= 2.0, "{card_id}"),
                0 => assert!(
                    (card.center_x() - trig.center_x()).abs() <= 2.0,
                    "{card_id}"
                ),
                _ => assert!((card.right() - trig.right()).abs() <= 2.0, "{card_id}"),
            }
            self.card.when(HoverAway).await;
            self.card.when(AdvanceMs(300)).await;
        }

        let bottom_cases = [
            (
                "hc-pos-bottom-left",
                "hc-pos-card-bottom-left",
                "hc-pos-text-bottom-left",
                "Positioned at Bottom Left",
                -1,
            ),
            (
                "hc-pos-bottom-center",
                "hc-pos-card-bottom-center",
                "hc-pos-text-bottom-center",
                "Positioned at Bottom Center",
                0,
            ),
            (
                "hc-pos-bottom-right",
                "hc-pos-card-bottom-right",
                "hc-pos-text-bottom-right",
                "Positioned at Bottom Right",
                1,
            ),
        ];
        for (trig_id, card_id, text_id, label, align) in bottom_cases {
            self.card.when(Hover(trig_id)).await;
            self.card.when(AdvanceMs(600)).await;
            self.card.then_text(text_id, label).await;
            let trig = self.card.then_bounds(trig_id).await;
            let card = self.card.then_bounds(card_id).await;
            assert!(((trig.top - card.bottom()) - 4.0).abs() <= 2.0, "{card_id}");
            match align {
                -1 => assert!((card.left - trig.left).abs() <= 2.0, "{card_id}"),
                0 => assert!(
                    (card.center_x() - trig.center_x()).abs() <= 2.0,
                    "{card_id}"
                ),
                _ => assert!((card.right() - trig.right()).abs() <= 2.0, "{card_id}"),
            }
            self.card.when(HoverAway).await;
            self.card.when(AdvanceMs(300)).await;
        }
    }

    pub(super) async fn compare_the_visible_headings_and_descriptions(&mut self) {
        self.card.given(&[OpenHoverCard]).await;
        self.card.then_text("panel-title", "HoverCard").await;
        self.card
            .then_text(
                "panel-description",
                "A hover card displays content when hovering over a trigger element, with configurable delays.",
            )
            .await;
        let expected = [
            (
                1,
                "Default",
                "Shows supporting information without changing the current view.",
            ),
            (
                2,
                "Rich Content",
                "Cards can contain avatars, typography, and structured details.",
            ),
            (
                3,
                "Long Content",
                "Bound the body and give the overflow one scroll owner, so a long card keeps its footprint.",
            ),
            (
                4,
                "Timing",
                "Open and close delays can match the interaction context.",
            ),
            (
                5,
                "Position",
                "Content can anchor to each side of its trigger.",
            ),
        ];
        for (index, heading, caption) in expected {
            self.card
                .then_text(&format!("hover-card-heading-{index}"), heading)
                .await;
            self.card
                .then_text(&format!("hover-card-caption-{index}"), caption)
                .await;
        }
    }
}
