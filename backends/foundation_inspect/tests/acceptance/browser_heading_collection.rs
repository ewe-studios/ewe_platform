//! Observe the heading order and footer association in the live document.
#![allow(
    clippy::assert_is_empty,
    clippy::needless_pass_by_value,
    clippy::unused_self,
    reason = "Test DSL keeps receiver and fixture shapes uniform"
)]

use ewe_specs::{Fixture, scenario, specification};
use foundation_inspect::shared::Snapshot;

use super::protocol_drivers::{
    browser::Browser,
    browser_contract::{AuthoredOutline, OutlineCaptureProtocol},
};

struct HeadingCollection<'a, F> {
    fixture: &'a mut F,
}

#[specification(tests = heading_collection_tests, fixture)]
impl<'a, F> HeadingCollection<'a, F>
where
    F: Fixture,
    F::ProtocolDriver: OutlineCaptureProtocol,
{
    fn new(fixture: &'a mut F) -> Self {
        Self { fixture }
    }

    // WHY: A heading rule needs the outline that the running application exposes.
    // WHAT: The capture skips unrendered headings and identifies the nearest footer.
    #[scenario]
    fn reads_live_headings_in_order_with_footer_identity(&mut self) {
        let page = self.given_a_page_with_headings_and_a_footer();
        let outline = self.when_i_capture_the_live_heading_sequence(page);
        self.then_i_see_the_visible_outline_with_footer_identity(outline);
    }

    // WHY: A heading inside a declared illustration does not extend the outline.
    // WHAT: Capture the surrounding levels and leave out the illustration's heading.
    #[scenario]
    fn omits_the_heading_inside_a_declared_mockup(&mut self) {
        let page = self.given_a_page_with_a_declared_mockup();
        let outline = self.when_i_capture_the_live_heading_sequence(page);
        self.then_i_see_only_the_authored_document_outline(outline);
    }

    // WHY: The document outline also helps visitors who use a screen reader.
    // WHAT: Capture rendered text that is visually clipped or only transparent.
    #[scenario]
    fn keeps_headings_that_are_clipped_or_transparent(&mut self) {
        let page = self.given_a_page_with_clipped_and_transparent_headings();
        let outline = self.when_i_capture_the_live_heading_sequence(page);
        self.then_i_see_the_screen_reader_and_reveal_headings(outline);
    }

    fn given_a_page_with_a_declared_mockup(&self) -> AuthoredOutline {
        AuthoredOutline::DeclaredMockup
    }

    fn given_a_page_with_clipped_and_transparent_headings(&self) -> AuthoredOutline {
        AuthoredOutline::ClippedAndTransparentHeadings
    }

    fn then_i_see_only_the_authored_document_outline(&self, snapshot: Snapshot) {
        let headings = snapshot.headings.expect("Read the visible outline");
        let text = headings
            .iter()
            .map(|heading| heading.text.as_str())
            .collect::<Vec<_>>();
        assert_eq!(text, ["Accounts", "Settings"]);
    }

    fn then_i_see_the_screen_reader_and_reveal_headings(&self, snapshot: Snapshot) {
        let headings = snapshot.headings.expect("Read the visible outline");
        let text = headings
            .iter()
            .map(|heading| heading.text.as_str())
            .collect::<Vec<_>>();
        assert_eq!(text, ["Accounts", "Navigation", "Settings"]);
    }

    fn given_a_page_with_headings_and_a_footer(&self) -> AuthoredOutline {
        AuthoredOutline::HeadingsAndFooter
    }

    fn when_i_capture_the_live_heading_sequence(&mut self, page: AuthoredOutline) -> Snapshot {
        self.fixture.protocol_driver().capture_outline(page)
    }

    fn then_i_see_the_visible_outline_with_footer_identity(&self, snapshot: Snapshot) {
        assert_eq!(snapshot.version, 1);
        assert_eq!(snapshot.surface, "browser");
        assert!(snapshot.document.is_some());
        assert!(snapshot.notes.is_empty());
        let headings = snapshot.headings.expect("Read the live heading sequence");
        assert_eq!(
            headings
                .iter()
                .map(|heading| (heading.level, heading.text.as_str()))
                .collect::<Vec<_>>(),
            [
                (2, "Accounts"),
                (4, "Site search"),
                (5, "Contact"),
                (6, "Address")
            ]
        );
        assert!(headings[0].footer.is_none());
        assert!(headings[1].footer.is_none());
        assert!(headings[2].footer.is_some());
        assert_eq!(headings[2].footer, headings[3].footer);
        let identities = headings
            .iter()
            .map(|heading| &heading.identity)
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(identities.len(), headings.len());
    }
}

heading_collection_tests!(chromium, Browser);
