use super::{dsl::RatingNavigationDsl, protocol::RatingNavigation};

pub(super) struct RatingNavigationSpec<'a, D> {
    rating: RatingNavigationDsl<'a, D>,
}

impl<'a, D: RatingNavigation> RatingNavigationSpec<'a, D> {
    pub(super) fn new(driver: &'a mut D) -> Self {
        Self {
            rating: RatingNavigationDsl::new(driver),
        }
    }

    pub(super) async fn clicking_the_editable_fifth_star_selects_five(&mut self) {
        self.rating.given_the_editable_fifth_star_is_clear();
        self.rating.when_i_click_the_editable_fifth_star().await;
        self.rating.then_the_editable_fifth_star_is_selected();
    }

    pub(super) async fn the_locked_fifth_star_refuses_focus(&mut self) {
        self.rating.given_i_selected_the_editable_fifth_star().await;
        let focused = self
            .rating
            .when_i_try_to_focus_the_locked_fifth_star()
            .await;
        RatingNavigationDsl::<D>::then_focus_is_refused(focused);
    }

    pub(super) async fn clicking_the_locked_fifth_star_preserves_three(&mut self) {
        self.rating
            .given_the_locked_rating_shows_three_and_refuses_focus()
            .await;
        self.rating.when_i_click_the_locked_fifth_star().await;
        self.rating.then_the_locked_rating_shows_three_stars();
    }

    pub(super) async fn right_moves_focus_from_the_fourth_to_the_fifth_star(&mut self) {
        self.rating
            .given_i_focused_the_editable_fourth_star_after_trying_the_locked_rating()
            .await;
        self.rating.when_i_press_right().await;
        self.rating.then_the_editable_fifth_star_has_focus();
    }

    pub(super) async fn enter_keeps_the_fifth_star_selected_after_right(&mut self) {
        self.rating
            .given_right_moved_focus_to_the_selected_fifth_star()
            .await;
        self.rating.when_i_press_enter().await;
        self.rating.then_the_editable_fifth_star_is_selected();
    }

    pub(super) async fn enter_on_the_fifth_star_selects_five(&mut self) {
        self.rating
            .given_i_focus_five_while_four_is_selected()
            .await;
        self.rating.when_i_press_enter().await;
        self.rating.then_the_editable_fifth_star_is_selected();
    }
}
