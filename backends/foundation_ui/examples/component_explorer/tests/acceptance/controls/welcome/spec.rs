//! Verify all `Welcome` (Introduction) acceptance scenarios against the Kit specification.

use super::{dsl::WelcomeSteps, protocol::WelcomePanel};
use foundation_ui::components::navigation::{
    WELCOME_ECOSYSTEM_ROWS, WELCOME_FEATURES, WELCOME_LAYER_ROWS, WELCOME_LINKS,
};

pub(super) struct WelcomeSpec<'a, P> {
    steps: WelcomeSteps<'a, P>,
}

impl<'a, P: WelcomePanel> WelcomeSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self {
            steps: WelcomeSteps::new(panel),
        }
    }

    pub(super) async fn open_introduction(&mut self) {
        self.steps.open().await;
        self.steps
            .expect_text("welcome-brand-title", "GPUI Kit")
            .await;
        let scroll = self.steps.bounds("welcome-scroll").await;
        let logo = self.steps.bounds("welcome-brand-logo").await;
        let title = self.steps.bounds("welcome-brand-title").await;
        assert!((logo.center_x() - scroll.center_x()).abs() <= 24.0);
        assert!((title.center_x() - scroll.center_x()).abs() <= 24.0);

        let langs = self.steps.bounds("welcome-languages").await;
        let badges = self.steps.bounds("welcome-badges").await;
        let lead = self.steps.bounds("welcome-lead").await;
        let docs = self.steps.bounds("welcome-docs-row").await;
        let features = self.steps.bounds("welcome-features-heading").await;
        assert!(title.top < langs.top);
        assert!(langs.top < badges.top);
        assert!(badges.top < lead.top);
        assert!(lead.top < docs.top);
        assert!(docs.top < features.top);
        assert!(!self.steps.has_node("welcome-zoom").await);
        assert!(!self.steps.has_node("welcome-reset").await);
    }

    pub(super) async fn scroll_to_framework_architecture(&mut self) {
        self.steps.open().await;
        self.steps.scroll_to("welcome-arch-heading").await;
        self.steps
            .expect_text("welcome-arch-heading", "Framework Architecture")
            .await;

        let c0 = self.steps.bounds("welcome-layer-col-0").await;
        let c1 = self.steps.bounds("welcome-layer-col-1").await;
        let c2 = self.steps.bounds("welcome-layer-col-2").await;
        self.steps
            .expect_text("welcome-layer-col-0", "gpui-component")
            .await;
        self.steps
            .expect_text("welcome-layer-col-1", "gpui-base")
            .await;
        self.steps
            .expect_text("welcome-layer-col-2", "gpui-shell")
            .await;
        assert!(c0.right() <= c1.left + 2.0);
        assert!(c1.right() <= c2.left + 2.0);

        for (r, row) in WELCOME_LAYER_ROWS.iter().enumerate() {
            for (c, expected) in row.iter().enumerate() {
                self.steps
                    .expect_text(&format!("welcome-layer-{r}-{c}"), expected)
                    .await;
            }
        }
        let diagram = self.steps.bounds("welcome-arch-diagram").await;
        let quote = self.steps.bounds("welcome-quote-text").await;
        let eco = self.steps.bounds("welcome-ecosystem-table").await;
        assert!(diagram.top < quote.top);
        assert!(quote.top < eco.top);
        self.steps
            .expect_text(
                "welcome-quote-text",
                "Behavior belongs to the foundation. Presentation belongs to the application.",
            )
            .await;
    }

    pub(super) async fn select_part_of_the_paragraph(&mut self) {
        self.steps.open().await;
        let full = self
            .steps
            .select_and_copy("welcome-summary", "a comprehensive", "editing capabilities")
            .await;
        assert!(!full.is_empty(), "Partial paragraph selection copies text");
        assert!(
            full.len() > 10,
            "Copied partial selection should span text: `{full}`"
        );
        let full_body = "GPUI Kit is a comprehensive Rust desktop application framework. It combines a production-ready UI system with application-grade data, layout, and editing capabilities, all built on a reusable foundation of behavior, state, and infrastructure. GPUI Kit ships 75+ documented components and primitives, WebAssembly support, AccessKit accessibility, UI integration testing, and an optional JavaScript extension runtime.";
        assert!(
            full_body.contains(&full),
            "Copied text `{full}` comes from first paragraph"
        );
        assert_ne!(full, full_body, "Selection covers part of the paragraph");
    }

    pub(super) async fn scroll_back_to_start(&mut self) {
        self.steps.open().await;
        self.steps.scroll_to("welcome-arch-diagram").await;
        assert!(self.steps.scroll_offset("welcome-scroll").await < -10.0);
        self.steps.scroll_top().await;
        assert!(self.steps.scroll_offset("welcome-scroll").await.abs() < 1.0);
        self.steps
            .expect_text("welcome-brand-title", "GPUI Kit")
            .await;
        self.steps
            .expect_text("welcome-link-english", "English")
            .await;
        self.steps.expect_text("welcome-link-zh", "简体中文").await;
    }

    pub(super) async fn inspect_the_language_and_badge_destinations(&mut self) {
        self.steps.open().await;
        let mut prev_top = 0.0_f32;
        for spec in &WELCOME_LINKS[..6] {
            self.steps.click(spec.id).await;
            self.steps
                .expect_text(
                    "welcome-link-destination",
                    &format!("Link destination: {}", spec.href),
                )
                .await;
            let bounds = self.steps.bounds(spec.id).await;
            assert!(bounds.top >= prev_top - 2.0);
            prev_top = prev_top.max(bounds.top);
        }
    }

    pub(super) async fn read_the_dependency_tree(&mut self) {
        self.steps.open().await;
        let kit = self.steps.bounds("welcome-dep-kit").await;
        let base = self.steps.bounds("welcome-dep-base").await;
        let comp = self.steps.bounds("welcome-dep-component").await;
        assert!(kit.top < base.top);
        assert!(base.top < comp.top);
        self.steps
            .expect_text(
                "welcome-dep-kit",
                "gpui-kit            The one crate applications depend on",
            )
            .await;
        self.steps
            .expect_text(
                "welcome-dep-base",
                "├── gpui-base       Unstyled behavior, state, and infrastructure",
            )
            .await;
        self.steps
            .expect_text(
                "welcome-dep-component",
                "└── gpui-component  GPUI Component: the complete styled UI system",
            )
            .await;
        self.steps
            .expect_text(
                "welcome-deps-note",
                "gpui-kit pins the matching GPUI release and re-exports GPUI, base, component, and assets, so a Rust application lists a single dependency. JavaScript extension hosts add gpui-shell separately; its default components feature supplies the styled catalog.",
            )
            .await;
    }

    pub(super) async fn read_the_ecosystem_comparison(&mut self) {
        self.steps.open().await;
        self.steps.scroll_to("welcome-ecosystem-table").await;
        for (r, row) in WELCOME_ECOSYSTEM_ROWS.iter().enumerate() {
            self.steps
                .expect_text(&format!("welcome-eco-{r}-0"), row[0])
                .await;
            self.steps
                .expect_text(&format!("welcome-eco-{r}-1"), row[1])
                .await;
        }
    }

    pub(super) async fn scroll_the_selected_heading_into_the_middle(&mut self) {
        self.steps.open().await;
        self.steps.scroll_to("welcome-dev-desktop-gallery").await;
        let copied = self
            .steps
            .select_and_copy("welcome-dev-desktop-gallery", "Desktop", "(Story)")
            .await;
        assert!(
            "Desktop Gallery (Story)".contains(&copied) && !copied.is_empty(),
            "Copied selected heading part: `{copied}`"
        );
    }

    pub(super) async fn read_features_in_order(&mut self) {
        self.steps.open().await;
        let mut prev_top = 0.0_f32;
        for (id, label, desc) in WELCOME_FEATURES {
            self.steps.scroll_to(id).await;
            self.steps
                .expect_text(&format!("{id}-label"), &format!("{label}:"))
                .await;
            self.steps.expect_text(&format!("{id}-desc"), desc).await;
            let bounds = self.steps.bounds(id).await;
            assert!(bounds.top > prev_top);
            prev_top = bounds.top;
        }
    }

    pub(super) async fn read_remaining_sections_in_order(&mut self) {
        self.steps.open().await;
        let headings = [
            ("welcome-heading-showcase", "Showcase"),
            ("welcome-heading-usage", "Usage"),
            ("welcome-heading-skills", "Skills for AI Coding Agents"),
            ("welcome-heading-development", "Development"),
            ("welcome-heading-compare", "Compare to others"),
            ("welcome-heading-related", "Related project: Native Shell"),
            ("welcome-heading-license", "License"),
        ];
        let mut prev_top = 0.0_f32;
        for (id, text) in headings {
            self.steps.scroll_to(id).await;
            self.steps.expect_text(id, text).await;
            let b = self.steps.bounds(id).await;
            assert!(b.top > prev_top);
            prev_top = b.top;
        }

        self.steps.scroll_to("welcome-heading-usage").await;
        let u1 = self.steps.bounds("welcome-subheading-gpui-fast").await;
        let u2 = self.steps.bounds("welcome-subheading-basic").await;
        let u3 = self.steps.bounds("welcome-subheading-icons").await;
        assert!(u1.top < u2.top && u2.top < u3.top);

        self.steps.scroll_to("welcome-heading-skills").await;
        self.steps
            .expect_text("welcome-subheading-claude", "Claude Code plugin")
            .await;

        self.steps.scroll_to("welcome-heading-development").await;
        let d1 = self.steps.bounds("welcome-dev-desktop-gallery").await;
        let d2 = self.steps.bounds("welcome-subheading-examples").await;
        assert!(d1.top < d2.top);
    }

    pub(super) async fn compare_the_visible_headings_and_descriptions(&mut self) {
        self.steps.open().await;
        self.steps.expect_text("panel-title", "Welcome").await;
        self.steps
            .expect_text(
                "panel-description",
                "UI components for building fantastic desktop application by using GPUI.",
            )
            .await;
    }
}
