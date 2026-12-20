use super::protocol::{Key, RatingNavigation, Star};

pub(super) struct RatingNavigationDsl<'a, D> {
    rating: &'a mut D,
}

impl<'a, D: RatingNavigation> RatingNavigationDsl<'a, D> {
    pub(super) fn new(rating: &'a mut D) -> Self {
        Self { rating }
    }

    pub(super) fn given_the_editable_fifth_star_is_clear(&self) {
        assert_eq!(self.rating.checked(Star::EditableFifth), Some(false));
    }

    pub(super) async fn given_i_selected_the_editable_fifth_star(&mut self) {
        self.given_the_editable_fifth_star_is_clear();
        self.when_i_click_the_editable_fifth_star().await;
        self.then_the_editable_fifth_star_is_selected();
    }

    pub(super) async fn given_the_locked_rating_shows_two_and_refuses_focus(&mut self) {
        self.given_i_selected_the_editable_fifth_star().await;
        let focused = self.when_i_try_to_focus_the_locked_fifth_star().await;
        Self::then_focus_is_refused(focused);
        self.then_the_locked_rating_shows_two_stars();
    }

    pub(super) async fn given_i_focused_the_editable_fourth_star_after_trying_the_locked_rating(
        &mut self,
    ) {
        self.given_the_locked_rating_shows_two_and_refuses_focus()
            .await;
        self.when_i_click_the_locked_fifth_star().await;
        self.then_the_locked_rating_shows_two_stars();
        assert!(self.rating.focus(Star::EditableFourth).await);
    }

    pub(super) async fn given_right_moved_focus_to_the_selected_fifth_star(&mut self) {
        self.given_i_focused_the_editable_fourth_star_after_trying_the_locked_rating()
            .await;
        self.when_i_press_right().await;
        self.then_the_editable_fifth_star_has_focus();
        self.then_the_editable_fifth_star_is_selected();
    }

    pub(super) async fn given_i_focus_five_while_four_is_selected(&mut self) {
        self.given_right_moved_focus_to_the_selected_fifth_star()
            .await;
        self.rating.click(Star::EditableFifth).await;
        assert!(self.rating.focus(Star::EditableFifth).await);
        assert_eq!(self.rating.checked(Star::EditableFourth), Some(true));
        self.given_the_editable_fifth_star_is_clear();
    }

    pub(super) async fn when_i_click_the_editable_fifth_star(&mut self) {
        self.rating.click(Star::EditableFifth).await;
    }

    pub(super) async fn when_i_try_to_focus_the_locked_fifth_star(&mut self) -> bool {
        self.rating.focus(Star::LockedFifth).await
    }

    pub(super) async fn when_i_click_the_locked_fifth_star(&mut self) {
        self.rating.click(Star::LockedFifth).await;
    }

    pub(super) async fn when_i_press_right(&mut self) {
        self.rating.press(Key::Right).await;
    }

    pub(super) async fn when_i_press_enter(&mut self) {
        self.rating.press(Key::Enter).await;
    }

    pub(super) fn then_the_editable_fifth_star_is_selected(&self) {
        assert_eq!(self.rating.checked(Star::EditableFifth), Some(true));
    }

    pub(super) fn then_four_stars_remain_filled(&self) {
        assert_eq!(self.rating.checked(Star::EditableFourth), Some(true));
        self.given_the_editable_fifth_star_is_clear();
    }

    pub(super) fn then_focus_is_refused(focused: bool) {
        assert!(!focused, "The locked fifth star refuses focus");
    }

    pub(super) fn then_the_locked_rating_shows_two_stars(&self) {
        assert_eq!(self.rating.checked(Star::LockedSecond), Some(true));
        assert_eq!(self.rating.checked(Star::LockedFifth), Some(false));
    }

    pub(super) fn then_the_editable_fifth_star_has_focus(&mut self) {
        assert_eq!(self.rating.focused_star(), Some(Star::EditableFifth));
    }
}
