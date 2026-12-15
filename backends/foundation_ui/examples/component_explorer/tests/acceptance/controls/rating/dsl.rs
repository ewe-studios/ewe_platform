use super::protocol::{Rating, RatingProtocol, Ratings, Size};

pub(super) struct RatingDsl<'a, D> {
    driver: &'a mut D,
    before: Option<Ratings>,
    after: Option<Ratings>,
}

impl<'a, D: RatingProtocol> RatingDsl<'a, D> {
    pub(super) fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            before: None,
            after: None,
        }
    }

    pub(super) async fn given_both_ratings_show_three_stars(&mut self) {
        self.before = Some(self.driver.open_ratings().await);
        assert_eq!(self.initial().mine, 3);
        assert_eq!(self.initial().green, 3);
    }

    pub(super) async fn given_a_locked_rating_shows_two_stars(&mut self) {
        self.before = Some(self.driver.open_ratings().await);
        assert_eq!(self.initial().locked, 2);
        assert!(self.initial().locked_unavailable);
    }

    pub(super) async fn given_all_ratings_use_medium_stars(&mut self) {
        self.before = Some(self.driver.open_ratings().await);
        assert_eq!(self.initial().size, Size::Medium);
        assert!(self
            .initial()
            .heights
            .iter()
            .flatten()
            .all(|height| *height > 0.));
    }

    pub(super) async fn when_i_choose_four_stars(&mut self) {
        self.after = Some(self.driver.choose_star(Rating::Mine, 4).await);
    }

    pub(super) async fn when_i_try_to_give_it_five_stars(&mut self) {
        self.after = Some(self.driver.choose_star(Rating::Locked, 5).await);
    }

    pub(super) async fn when_i_choose_the_third_filled_star(&mut self) {
        self.after = Some(self.driver.choose_star(Rating::Mine, 3).await);
    }

    pub(super) async fn when_i_give_the_green_rating_five_stars(&mut self) {
        self.after = Some(self.driver.choose_star(Rating::Green, 5).await);
    }

    pub(super) async fn when_i_choose_large_stars(&mut self) {
        self.after = Some(self.driver.choose_size(Size::Large).await);
    }

    fn initial(&self) -> &Ratings {
        self.before.as_ref().expect("Observe the initial ratings")
    }

    fn result(&self) -> &Ratings {
        self.after
            .as_ref()
            .expect("Observe the ratings after my choice")
    }

    fn both_ratings_show(&self, stars: usize) {
        let result = self.result();
        assert_eq!(result.mine, stars);
        assert_eq!(result.green, stars);
        assert_eq!(result.changes, self.initial().changes + 1);
    }

    pub(super) fn then_both_ratings_show_four_stars(&self) {
        self.both_ratings_show(4);
    }

    pub(super) fn then_it_keeps_two_stars_and_records_no_change(&self) {
        let result = self.result();
        assert_eq!(result.locked, 2);
        assert_eq!(result.changes, self.initial().changes);
        assert!(result.locked_unavailable);
    }

    pub(super) fn then_both_ratings_show_two_stars(&self) {
        self.both_ratings_show(2);
    }

    pub(super) fn then_only_the_green_rating_changes_to_five_stars(&self) {
        let result = self.result();
        assert_eq!(result.green, 5);
        assert_eq!(result.mine, self.initial().mine);
        assert_eq!(result.locked, self.initial().locked);
        assert_eq!(result.changes, self.initial().changes + 1);
    }

    pub(super) fn then_all_stars_grow_and_the_ratings_stay_the_same(&self) {
        let result = self.result();
        assert_eq!(result.size, Size::Large);
        for (old, new) in self
            .initial()
            .heights
            .iter()
            .flatten()
            .zip(result.heights.iter().flatten())
        {
            assert!(new > old, "Each star grows from {old} to {new}");
        }
        assert_eq!(result.mine, self.initial().mine);
        assert_eq!(result.green, self.initial().green);
        assert_eq!(result.locked, self.initial().locked);
        assert_eq!(result.changes, self.initial().changes);
    }
}
