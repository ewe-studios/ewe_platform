#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Star {
    EditableFourth,
    EditableFifth,
    LockedSecond,
    LockedFifth,
}

#[derive(Clone, Copy)]
pub(super) enum Key {
    Right,
    Enter,
}

pub(super) trait RatingNavigation {
    async fn click(&mut self, star: Star);
    async fn focus(&mut self, star: Star) -> bool;
    async fn press(&mut self, key: Key);
    fn focused_star(&mut self) -> Option<Star>;
    fn checked(&self, star: Star) -> Option<bool>;
}
