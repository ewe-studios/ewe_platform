use foundation_ui_native::desktop::HeadlessDesktop;
use std::future::{ready, Future};

use super::protocol::{Key, RatingNavigation, Star};
use crate::simulated_rating::{click, open, resize};

pub(super) struct DesktopRating(HeadlessDesktop);

impl DesktopRating {
    pub(super) async fn open(server: bool) -> Self {
        let mut desktop = open(server).await;
        resize(&mut desktop, 1320.);
        resize(&mut desktop, 640.);
        Self(desktop)
    }
}

impl RatingNavigation for DesktopRating {
    async fn click(&mut self, star: Star) {
        click(&mut self.0, star_name(star));
    }

    fn focus(&mut self, star: Star) -> impl Future<Output = bool> {
        ready(self.0.focus_named(star_name(star)))
    }

    fn press(&mut self, key: Key) -> impl Future<Output = ()> {
        self.0.press_key(match key {
            Key::Right => "right",
            Key::Enter => "enter",
        });
        if matches!(key, Key::Enter) {
            self.0.redraw();
        }
        ready(())
    }

    fn focused_star(&mut self) -> Option<Star> {
        let name = self.0.focused_name()?;
        [
            Star::EditableFourth,
            Star::EditableFifth,
            Star::LockedSecond,
            Star::LockedFifth,
        ]
        .into_iter()
        .find(|&star| name == star_name(star))
    }

    fn checked(&self, star: Star) -> Option<bool> {
        self.0.checked_flag(star_name(star))
    }
}

fn star_name(star: Star) -> &'static str {
    match star {
        Star::EditableFourth => "rating-stars-4",
        Star::EditableFifth => "rating-stars-5",
        Star::LockedSecond => "rating-disabled-2",
        Star::LockedFifth => "rating-disabled-5",
    }
}
