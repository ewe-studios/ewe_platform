//! Read the native radio group states for the rating examples.

use super::super::super::protocol::{Rating, RatingProtocol, Ratings, Size};
use crate::infra::{
    CheckboxState, DesktopDriver, ElementRole, ElementSelector, Example, WindowObservation,
    WindowRequest, WindowStep,
};
use std::time::Duration;

fn star_name(rating: Rating, star: usize) -> String {
    let group = match rating {
        Rating::Mine => "rating-stars",
        Rating::Green => "rating-green",
        Rating::Locked => "rating-disabled",
    };
    format!("{group}-{star}")
}

const SIZES: [(Size, &str); 4] = [
    (Size::ExtraSmall, "rating-size-extra-small"),
    (Size::Small, "rating-size-small"),
    (Size::Medium, "rating-size-medium"),
    (Size::Large, "rating-size-large"),
];

fn request(target: Option<String>) -> WindowRequest {
    let mut required = vec![ElementSelector {
        id: "rating-changes".into(),
        role: ElementRole::Text,
        require_bounds: true,
        border: None,
    }];
    let stars = [Rating::Mine, Rating::Green, Rating::Locked]
        .into_iter()
        .flat_map(|group| (1..=5).map(move |index| star_name(group, index)));
    let sizes = SIZES.into_iter().map(|(_, name)| name.to_owned());
    required.extend(stars.chain(sizes).map(|id| ElementSelector {
        id,
        role: ElementRole::RadioButton,
        require_bounds: true,
        border: None,
    }));
    WindowRequest {
        required,
        steps: target
            .into_iter()
            .map(|id| WindowStep::Press { id })
            .collect(),
        ..WindowRequest::default()
    }
}

fn checked(window: &WindowObservation, name: &str) -> bool {
    match window.elements[name].state {
        Some(CheckboxState::Checked) => true,
        Some(CheckboxState::Unchecked) => false,
        other => panic!("Expected checked or unchecked radio {name}, found {other:?}"),
    }
}

fn selected(window: &WindowObservation, rating: Rating) -> usize {
    let mut values = (1..=5).filter(|star| checked(window, &star_name(rating, *star)));
    let selected = values.next().unwrap_or(0);
    assert!(values.next().is_none(), "Read one rating for {rating:?}");
    selected
}

fn observe(window: &WindowObservation) -> Ratings {
    let mine = selected(window, Rating::Mine);
    let green = selected(window, Rating::Green);
    let locked = selected(window, Rating::Locked);
    let mut sizes = SIZES.into_iter().filter(|(_, name)| checked(window, name));
    let (size, _) = sizes.next().expect("Find the selected star size");
    assert!(sizes.next().is_none(), "Read one selected size");
    let heights = [Rating::Mine, Rating::Green, Rating::Locked].map(|rating| {
        std::array::from_fn(|index| {
            window.elements[&star_name(rating, index + 1)]
                .bounds
                .expect("Measure the star")
                .height
        })
    });
    let locked_unavailable = (1..=5).all(|star| {
        !window.elements[&star_name(Rating::Locked, star)]
            .enabled
            .expect("Read the native enabled state")
    });
    let changes = window.elements["rating-changes"]
        .text
        .split_whitespace()
        .last()
        .expect("Find the change count")
        .parse()
        .expect("Read a numeric change count");
    Ratings {
        mine,
        green,
        locked,
        size,
        heights,
        locked_unavailable,
        changes,
    }
}

impl RatingProtocol for DesktopDriver {
    async fn open_ratings(&mut self) -> Ratings {
        self.open_example(Example::Rating).await;
        observe(&self.observe(request(None)).await)
    }

    async fn choose_star(&mut self, rating: Rating, star: usize) -> Ratings {
        let action = request(Some(star_name(rating, star)));
        if matches!(rating, Rating::Locked) {
            return observe(&self.observe(action).await);
        }
        let before = self.observe(request(None)).await;
        let count = &before.elements["rating-changes"].text;
        let after = self
            .observe_until(action, Duration::from_millis(50), |window| {
                window.elements["rating-changes"].text != *count
            })
            .await;
        observe(&after)
    }

    async fn choose_size(&mut self, size: Size) -> Ratings {
        let (_, target) = SIZES
            .into_iter()
            .find(|(choice, _)| *choice == size)
            .expect("Find the requested size");
        let after = self
            .observe_until(
                request(Some(target.into())),
                Duration::from_millis(50),
                |window| checked(window, target),
            )
            .await;
        observe(&after)
    }
}
