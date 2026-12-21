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
    required.push(ElementSelector {
        id: "rating-size".into(),
        role: ElementRole::Button,
        require_bounds: true,
        border: None,
    });
    required.extend(stars.map(|id| ElementSelector {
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
    let states: [bool; 5] =
        std::array::from_fn(|index| checked(window, &star_name(rating, index + 1)));
    let filled = states.iter().take_while(|flag| **flag).count();
    assert!(
        states[filled..].iter().all(|flag| !flag),
        "All filled stars precede all empty stars for {rating:?}"
    );
    filled
}

fn observe(window: &WindowObservation) -> Ratings {
    let mine = selected(window, Rating::Mine);
    let green = selected(window, Rating::Green);
    let locked = selected(window, Rating::Locked);
    let size = match window.elements["rating-size"].text.as_str() {
        "Size: XSmall" => Size::ExtraSmall,
        "Size: Small" => Size::Small,
        "Size: Medium" => Size::Medium,
        "Size: Large" => Size::Large,
        other => panic!("Unexpected size label {other}"),
    };
    for rating in [Rating::Mine, Rating::Locked, Rating::Green] {
        for pos in 1..=5 {
            let star = &window.elements[&star_name(rating, pos)];
            assert_eq!(
                star.enabled,
                Some(!matches!(rating, Rating::Locked)),
                "{rating:?} {pos}"
            );
        }
    }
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
        locked_unavailable,
        changes,
        size,
        heights,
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
        let before = self.observe(request(None)).await;
        let current = observe(&before).size;
        let mut menu = request(Some("rating-size".into()));
        menu.required.extend(SIZES.map(|(_, id)| ElementSelector {
            id: id.into(),
            role: ElementRole::RadioButton,
            require_bounds: true,
            border: None,
        }));
        let opened = self.observe(menu).await;
        for (choice, id) in SIZES {
            assert_eq!(checked(&opened, id), choice == current);
        }
        let after = self
            .observe_until(
                request(Some(target.into())),
                Duration::from_millis(50),
                |window| {
                    window.elements["rating-size"].text
                        == match size {
                            Size::ExtraSmall => "Size: XSmall",
                            Size::Small => "Size: Small",
                            Size::Medium => "Size: Medium",
                            Size::Large => "Size: Large",
                        }
                },
            )
            .await;
        observe(&after)
    }
}
