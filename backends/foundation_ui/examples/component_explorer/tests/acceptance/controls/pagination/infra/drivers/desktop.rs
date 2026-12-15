//! Read page summaries and press named controls in the Explorer window.

use super::super::super::protocol::{Destination, Page, PaginationProtocol, Results};
use crate::infra::{
    DesktopDriver, ElementRole, ElementSelector, Example, WindowObservation, WindowRequest,
    WindowStep,
};
use foundation_ui_native::infrastructure::testing::desktop::TextChange;

const CHANGES: &str = "pagination-changes";

impl Results {
    fn name(self) -> &'static str {
        match self {
            Self::Large => "pagination",
            Self::Disabled => "pagination-locked",
            Self::Default => "pagination-default",
            Self::Compact => "pagination-compact",
        }
    }

    fn target(self, destination: Destination) -> String {
        let name = self.name();
        match destination {
            Destination::Number(page) => format!("{name}-page-{page}"),
            Destination::Previous => format!("{name}-previous"),
            Destination::Next => format!("{name}-next"),
        }
    }

    fn request(self) -> WindowRequest {
        let name = self.name();
        let selector = |id: String, role| ElementSelector {
            id,
            role,
            require_bounds: true,
            border: None,
        };
        let required = vec![
            selector(format!("{name}-current"), ElementRole::Text),
            selector(CHANGES.into(), ElementRole::Text),
            selector(self.target(Destination::Next), ElementRole::Button),
            selector(self.target(Destination::Previous), ElementRole::Button),
        ];
        let mut request = WindowRequest {
            required,
            ..WindowRequest::default()
        };
        if matches!(self, Self::Compact) {
            request.absent = (1..=10)
                .map(|number| {
                    selector(
                        self.target(Destination::Number(number)),
                        ElementRole::Button,
                    )
                })
                .collect();
        }
        request
    }
}

fn read_page(window: &WindowObservation, results: Results) -> Page {
    let summary = &window.elements[&format!("{}-current", results.name())].text;
    let (number, total) = summary
        .strip_prefix("Page ")
        .and_then(|text| text.split_once(" of "))
        .expect("Read the page and total");
    let changes = &window.elements[CHANGES].text;
    Page {
        next_enabled: window.elements[&results.target(Destination::Next)]
            .enabled
            .expect("Read the enabled state of Next"),
        number: number.parse().expect("Read the page number"),
        total: total.parse().expect("Read the page total"),
        changes: changes
            .strip_prefix("Page changes: ")
            .expect("Read the change count")
            .parse()
            .expect("Read a number"),
    }
}

impl PaginationProtocol for DesktopDriver {
    async fn open_pages(&mut self, results: Results) -> Page {
        self.open_example(Example::Pagination).await;
        let window = self.observe(results.request()).await;
        read_page(&window, results)
    }

    async fn navigate(
        &mut self,
        results: Results,
        destination: Destination,
        before: &Page,
    ) -> Page {
        let mut request = results.request();
        request.steps.push(WindowStep::Press {
            id: results.target(destination),
        });
        if !matches!(results, Results::Disabled) {
            request.text_change = Some(TextChange {
                id: CHANGES.into(),
                previous: format!("Page changes: {}", before.changes),
            });
        }
        let window = self.observe(request).await;
        read_page(&window, results)
    }
}
