//! Run the Pagination acceptance suite through the simulated desktop host.

#[path = "dsl.rs"]
mod dsl;
#[path = "protocol.rs"]
mod protocol;
#[path = "spec.rs"]
mod spec;

mod valtron {
    pub use foundation_core::valtron::valtron_test as test;
}

use std::future::{ready, Future};

use ewe_specs::AsyncFixture;
use foundation_ui_native::desktop::HeadlessDesktop;
use protocol::{Destination, Page, PaginationProtocol, Results};
use spec::{cases, PaginationSpec};

use super::{click_named, HeadlessSession};

const CHANGES: &str = "pagination-changes";

struct Fixture<const SERVER: bool>(Option<HeadlessSession>);
type Local = Fixture<false>;
type Server = Fixture<true>;

cases!(desktop_local, Local);
cases!(desktop_in_process_server, Server);

impl<const SERVER: bool> AsyncFixture for Fixture<SERVER> {
    type ProtocolDriver = Self;

    fn setup() -> impl Future<Output = Self> {
        ready(Self(None))
    }

    async fn prepare(&mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.0 = Some(
            HeadlessSession::open(SERVER, 1320., 900., false, |host| {
                assert!(host.enter_named("catalog-components"), "Open Components");
                assert!(host.enter_named("Pagination"), "Open Pagination");
                host.redraw();
            })
            .await,
        );
        Ok(())
    }

    fn protocol_driver(&mut self) -> &mut Self {
        self
    }

    fn shutdown(mut self) -> impl Future<Output = ()> {
        if let Some(session) = self.0.take() {
            session.close();
        }
        ready(())
    }
}

fn prefix(results: Results) -> &'static str {
    match results {
        Results::Large => "pagination",
        Results::Disabled => "pagination-locked",
        Results::Default => "pagination-default",
        Results::Compact => "pagination-compact",
    }
}

fn target_id(results: Results, destination: Destination) -> String {
    let base = prefix(results);
    match destination {
        Destination::Number(page) => format!("{base}-page-{page}"),
        Destination::Previous => format!("{base}-previous"),
        Destination::Next => format!("{base}-next"),
    }
}

fn read_page(app: &mut HeadlessDesktop, results: Results) -> Page {
    let base = prefix(results);
    if matches!(results, Results::Compact) {
        for number in 1..=10 {
            assert!(
                app.named_bounds(&target_id(results, Destination::Number(number)))
                    .is_none(),
                "Compact pagination hides numbered page buttons"
            );
        }
    }
    let summary = app
        .named_text(&format!("{base}-current"))
        .expect("Read the current page summary");
    let (number, total) = summary
        .strip_prefix("Page ")
        .and_then(|text| text.split_once(" of "))
        .expect("Read the page and total");
    let changes = app
        .named_text(CHANGES)
        .expect("Read the pagination change count");
    Page {
        next_enabled: app
            .named_enabled(&target_id(results, Destination::Next))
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

impl<const SERVER: bool> PaginationProtocol for Fixture<SERVER> {
    fn open_pages(&mut self, results: Results) -> impl Future<Output = Page> {
        let session = self.0.as_ref().expect("Open the Pagination fixture");
        ready(session.run(move |app| read_page(app, results)))
    }

    fn navigate(
        &mut self,
        results: Results,
        destination: Destination,
        _before: &Page,
    ) -> impl Future<Output = Page> {
        let session = self.0.as_ref().expect("Open the Pagination fixture");
        ready(session.run(move |app| {
            let target = target_id(results, destination);
            click_named(app, &target, Some("pagination-default-heading"));
            read_page(app, results)
        }))
    }
}
