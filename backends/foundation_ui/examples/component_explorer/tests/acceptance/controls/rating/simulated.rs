//! Run the Rating acceptance suite through the simulated desktop host.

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
use protocol::{Rating, RatingProtocol, Ratings, Size};
use spec::{cases, RatingSpec};

use super::{click_named, HeadlessSession};

struct Fixture<const SERVER: bool>(Option<HeadlessSession>);
type Local = Fixture<false>;
type Server = Fixture<true>;

cases!(desktop_local, Local);
cases!(desktop_in_process_server, Server);

const SIZES: [(Size, &str); 4] = [
    (Size::ExtraSmall, "rating-size-extra-small"),
    (Size::Small, "rating-size-small"),
    (Size::Medium, "rating-size-medium"),
    (Size::Large, "rating-size-large"),
];

impl<const SERVER: bool> AsyncFixture for Fixture<SERVER> {
    type ProtocolDriver = Self;

    fn setup() -> impl Future<Output = Self> {
        ready(Self(None))
    }

    async fn prepare(&mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.0 = Some(
            HeadlessSession::open(SERVER, 1320., 900., false, |host| {
                assert!(host.enter_named("catalog-components"), "Open Components");
                assert!(host.enter_named("Rating"), "Open Rating");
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

fn star_name(rating: Rating, star: usize) -> String {
    let group = match rating {
        Rating::Mine => "rating-stars",
        Rating::Green => "rating-green",
        Rating::Locked => "rating-disabled",
    };
    format!("{group}-{star}")
}

fn selected(app: &HeadlessDesktop, rating: Rating) -> usize {
    let states: [bool; 5] = std::array::from_fn(|index| {
        app.checked_flag(&star_name(rating, index + 1))
            .expect("Read star checked state")
    });
    let filled = states.iter().take_while(|flag| **flag).count();
    assert!(
        states[filled..].iter().all(|flag| !flag),
        "All filled stars precede all empty stars for {rating:?}"
    );
    filled
}

fn observe(app: &mut HeadlessDesktop) -> Ratings {
    let mine = selected(app, Rating::Mine);
    let green = selected(app, Rating::Green);
    let locked = selected(app, Rating::Locked);
    let size = match app
        .named_text("rating-size")
        .expect("Read the Rating size label")
        .as_str()
    {
        "Size: XSmall" => Size::ExtraSmall,
        "Size: Small" => Size::Small,
        "Size: Medium" => Size::Medium,
        "Size: Large" => Size::Large,
        other => panic!("Unexpected size label {other}"),
    };
    for rating in [Rating::Mine, Rating::Locked, Rating::Green] {
        for pos in 1..=5 {
            assert_eq!(
                app.named_enabled(&star_name(rating, pos)),
                Some(!matches!(rating, Rating::Locked)),
                "{rating:?} {pos}"
            );
        }
    }
    let heights = [Rating::Mine, Rating::Green, Rating::Locked].map(|rating| {
        std::array::from_fn(|index| {
            app.named_bounds(&star_name(rating, index + 1))
                .expect("Measure the star")
                .size
                .height
                .into()
        })
    });
    let locked_unavailable = (1..=5).all(|star| {
        !app.named_enabled(&star_name(Rating::Locked, star))
            .expect("Read the native enabled state")
    });
    let changes = app
        .named_text("rating-changes")
        .expect("Read the Rating change count")
        .split_whitespace()
        .last()
        .expect("Find the change count")
        .parse()
        .expect("Read a numeric change count");
    Ratings {
        mine,
        green,
        locked,
        locked_unavailable,
        changes,
        size,
        heights,
    }
}

impl<const SERVER: bool> RatingProtocol for Fixture<SERVER> {
    fn open_ratings(&mut self) -> impl Future<Output = Ratings> {
        let session = self.0.as_ref().expect("Open the Rating fixture");
        ready(session.run(observe))
    }

    fn choose_star(&mut self, rating: Rating, star: usize) -> impl Future<Output = Ratings> {
        let session = self.0.as_ref().expect("Open the Rating fixture");
        ready(session.run(move |app| {
            click_named(app, &star_name(rating, star), Some("rating-stars-heading"));
            observe(app)
        }))
    }

    fn choose_size(&mut self, size: Size) -> impl Future<Output = Ratings> {
        let session = self.0.as_ref().expect("Open the Rating fixture");
        ready(session.run(move |app| {
            let current = observe(app).size;
            click_named(app, "rating-size", Some("rating-stars-heading"));
            for (choice, id) in SIZES {
                assert_eq!(app.checked_flag(id), Some(choice == current));
            }
            let (_, target) = SIZES
                .into_iter()
                .find(|(choice, _)| *choice == size)
                .expect("Find the requested size");
            click_named(app, target, Some("rating-stars-heading"));
            observe(app)
        }))
    }
}
