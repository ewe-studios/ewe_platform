//! Express star choices and their outcomes independently of the desktop host.

#[derive(Debug, Clone, Copy)]
pub(super) enum Rating {
    Mine,
    Green,
    Locked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Size {
    ExtraSmall,
    Small,
    Medium,
    Large,
}

#[derive(Debug)]
pub(super) struct Ratings {
    pub mine: usize,
    pub green: usize,
    pub locked: usize,
    pub locked_unavailable: bool,
    pub changes: usize,
    pub size: Size,
    pub heights: [[f64; 5]; 3],
}

pub(super) trait RatingProtocol {
    async fn open_ratings(&mut self) -> Ratings;
    async fn choose_star(&mut self, rating: Rating, star: usize) -> Ratings;
    async fn choose_size(&mut self, size: Size) -> Ratings;
}
