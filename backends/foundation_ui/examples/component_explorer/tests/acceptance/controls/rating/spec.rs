//! A rating can change only when the owner permits a change.

use ewe_specs::{scenario, specification, AsyncFixture};

use super::{dsl::RatingDsl, protocol::RatingProtocol};

pub(super) struct RatingSpec<'a, F: AsyncFixture> {
    ratings: RatingDsl<'a, F::ProtocolDriver>,
}

#[specification(tests = rating_cases, async_fixture)]
impl<'a, F> RatingSpec<'a, F>
where
    F: AsyncFixture,
    F::ProtocolDriver: RatingProtocol,
{
    pub(super) fn new(fixture: &'a mut F) -> Self {
        Self {
            ratings: RatingDsl::new(fixture.protocol_driver()),
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn my_new_rating_also_appears_in_green(&mut self) {
        self.ratings.given_both_ratings_show_three_stars().await;
        self.ratings.when_i_choose_four_stars().await;
        self.ratings.then_both_ratings_show_four_stars();
    }

    #[scenario]
    #[valtron::test]
    pub async fn a_locked_rating_rejects_my_change(&mut self) {
        self.ratings.given_a_locked_rating_shows_two_stars().await;
        self.ratings.when_i_try_to_give_it_five_stars().await;
        self.ratings.then_it_keeps_two_stars_and_records_no_change();
    }

    #[scenario]
    #[valtron::test]
    pub async fn choosing_a_filled_star_lowers_my_rating(&mut self) {
        self.ratings.given_both_ratings_show_three_stars().await;
        self.ratings.when_i_choose_the_third_filled_star().await;
        self.ratings.then_both_ratings_show_two_stars();
    }

    #[scenario]
    #[valtron::test]
    pub async fn i_can_change_the_green_rating_separately(&mut self) {
        self.ratings.given_both_ratings_show_three_stars().await;
        self.ratings.when_i_give_the_green_rating_five_stars().await;
        self.ratings
            .then_only_the_green_rating_changes_to_five_stars();
    }

    #[scenario]
    #[valtron::test]
    pub async fn larger_stars_keep_my_ratings(&mut self) {
        self.ratings.given_all_ratings_use_medium_stars().await;
        self.ratings.when_i_choose_large_stars().await;
        self.ratings
            .then_all_stars_grow_and_the_ratings_stay_the_same();
    }
}

pub(super) use rating_cases as cases;
