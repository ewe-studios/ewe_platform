//! Run the same Carousel scenarios on either delivery mode.
use super::{
    dsl::Steps,
    protocol::{
        Gallery,
        Item::{Arrow, First, Last, Page},
        Section::*,
    },
};

impl<D: Gallery> Steps<D> {
    pub(super) fn opening(&mut self) {
        self.given_the_gallery_is_open();
        self.when_i_open_carousel();
        self.then_i_see_the_six_examples();
    }

    pub(super) fn copy(&mut self) {
        self.given_the_gallery_is_open();
        self.when_i_open_carousel();
        self.then_i_see_the_gallery_copy();
    }

    pub(super) fn vertical_upper_bound(&mut self) {
        self.given_i_see_slide(Vertical, 1);
        self.when_i_press(Vertical, "up");
        self.then_i_see_slide(Vertical, 1);
    }

    pub(super) fn vertical_lower_bound(&mut self) {
        self.given_i_see_slide(Vertical, 1);
        self.when_i_press(Vertical, "end");
        self.then_i_see_slide(Vertical, 2);
        self.when_i_press(Vertical, "down");
        self.then_i_see_slide(Vertical, 2);
    }

    pub(super) fn vertical_home(&mut self) {
        self.given_i_see_slide(Vertical, 1);
        self.when_i_press(Vertical, "end");
        self.then_i_see_slide(Vertical, 2);
        self.when_i_press(Vertical, "home");
        self.then_i_see_slide(Vertical, 1);
    }

    pub(super) fn vertical_up_from_end(&mut self) {
        self.given_i_see_slide(Vertical, 1);
        self.when_i_press(Vertical, "end");
        self.then_i_see_slide(Vertical, 2);
        self.when_i_press(Vertical, "up");
        self.then_i_see_slide(Vertical, 1);
    }

    pub(super) fn multiple_end(&mut self) {
        self.given_i_see_slide(Multiple, 1);
        self.when_i_press(Multiple, "end");
        self.then_i_see_slide(Multiple, 3);
    }

    pub(super) fn multiple_right_bound(&mut self) {
        self.given_i_see_slide(Multiple, 1);
        self.when_i_press(Multiple, "end");
        self.then_i_see_slide(Multiple, 3);
        self.when_i_press(Multiple, "right");
        self.then_i_see_slide(Multiple, 3);
    }

    pub(super) fn multiple_left(&mut self) {
        self.given_i_see_slide(Multiple, 1);
        self.when_i_press(Multiple, "end");
        self.then_i_see_slide(Multiple, 3);
        self.when_i_press(Multiple, "left");
        self.then_i_see_slide(Multiple, 2);
    }

    pub(super) fn pointer_then_left(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_return_with_left();
        self.then_i_see_slide(Basic, 1);
    }

    pub(super) fn space_on_next(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_activate_next_with_space();
        self.then_i_see_slide(Basic, 2);
    }

    pub(super) fn repeat_page(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_click(Page(Basic, 2));
        self.then_i_see_slide(Basic, 2);
        self.when_i_click(Page(Basic, 2));
        self.then_i_see_slide(Basic, 2);
    }

    pub(super) fn hover_forward(&mut self) {
        self.given_i_see_slide(Custom, 1);
        self.when_i_hover_over_forward();
        self.then_forward_keeps_its_label_and_tip();
        self.then_i_see_slide(Custom, 1);
    }

    pub(super) fn cross_axis(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_drag_diagonally();
        self.then_i_see_slide(Basic, 1);
    }

    pub(super) fn pass_scroll(&mut self) {
        self.given_i_see_slide(Vertical, 1);
        self.when_i_press(Vertical, "end");
        self.then_i_see_slide(Vertical, 2);
        self.when_i_scroll_vertically(true);
        self.then_i_see_slide(Vertical, 2);
    }

    pub(super) fn keep_scroll(&mut self) {
        self.given_i_see_slide(Vertical, 1);
        self.when_i_scroll_vertically(false);
        self.then_i_see_slide(Vertical, 2);
    }

    pub(super) fn cancel_scroll(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_cancel_the_swipe();
        self.then_i_see_slide(Basic, 1);
    }

    pub(super) fn wheel_pair(&mut self) {
        self.given_i_see_slide(Multiple, 1);
        self.when_i_scroll_twice();
        self.then_i_see_slide(Multiple, 2);
    }

    pub(super) fn drag_below_threshold(&mut self) {
        self.given_i_see_slide(Looping, 1);
        self.when_i_drag_and_release(Looping, 1, -0.2);
        self.then_i_see_slide(Looping, 1);
    }

    pub(super) fn drag_wrap_previous(&mut self) {
        self.given_i_see_slide(Looping, 1);
        self.when_i_drag_and_release(Looping, 1, -0.25);
        self.then_i_see_slide(Looping, 4);
    }

    pub(super) fn drag_wrap_next(&mut self) {
        self.given_i_see_slide(Looping, 1);
        self.when_i_press(Looping, "end");
        self.then_i_see_slide(Looping, 4);
        self.when_i_drag_and_release(Looping, 4, 0.25);
        self.then_i_see_slide(Looping, 1);
    }

    pub(super) fn repeat_last(&mut self) {
        self.given_i_see_slide(Controlled, 2);
        self.when_i_click(Last);
        self.then_i_see_slide(Controlled, 3);
        self.when_i_click(Last);
        self.then_i_see_slide(Controlled, 3);
    }

    pub(super) fn controlled_drag(&mut self) {
        self.given_i_see_slide(Controlled, 2);
        self.when_i_drag_and_release(Controlled, 2, 0.65);
        self.then_i_see_slide(Controlled, 3);
    }

    pub(super) fn reduced_motion(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_click(Page(Basic, 3));
        self.then_i_see_slide(Basic, 3);
    }

    pub(super) fn reopen_large(&mut self) {
        self.given_i_see_slide(Custom, 1);
        self.when_i_click(Arrow(Custom, true));
        self.then_i_see_slide(Custom, 2);
        self.when_i_reopen_large();
        self.then_large_padding_is_visible();
        self.then_i_see_slide(Custom, 2);
    }

    pub(super) fn right(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_press(Basic, "right");
        self.then_i_see_slide(Basic, 2);
    }

    pub(super) fn left(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_press(Basic, "right");
        self.then_i_see_slide(Basic, 2);
        self.when_i_press(Basic, "left");
        self.then_i_see_slide(Basic, 1);
    }

    pub(super) fn third(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_click(Page(Basic, 3));
        self.then_i_see_slide(Basic, 3);
    }

    pub(super) fn forward(&mut self) {
        self.given_i_see_slide(Custom, 1);
        self.when_i_click(Arrow(Custom, true));
        self.then_i_see_slide(Custom, 2);
    }

    pub(super) fn back(&mut self) {
        self.given_i_see_slide(Custom, 1);
        self.when_i_click(Arrow(Custom, true));
        self.then_i_see_slide(Custom, 2);
        self.when_i_click(Arrow(Custom, false));
        self.then_i_see_slide(Custom, 1);
    }

    pub(super) fn row_next(&mut self) {
        self.given_i_see_slide(Multiple, 1);
        self.when_i_click(Arrow(Multiple, true));
        self.then_i_see_slide(Multiple, 2);
    }

    pub(super) fn down(&mut self) {
        self.given_i_see_slide(Vertical, 1);
        self.when_i_press(Vertical, "down");
        self.then_i_see_slide(Vertical, 2);
    }

    pub(super) fn up(&mut self) {
        self.given_i_see_slide(Vertical, 1);
        self.when_i_press(Vertical, "down");
        self.then_i_see_slide(Vertical, 2);
        self.when_i_press(Vertical, "up");
        self.then_i_see_slide(Vertical, 1);
    }

    pub(super) fn wrap_next(&mut self) {
        self.given_i_see_slide(Looping, 1);
        self.when_i_press(Looping, "end");
        self.then_i_see_slide(Looping, 4);
        self.when_i_click(Arrow(Looping, true));
        self.then_i_see_slide(Looping, 1);
    }

    pub(super) fn wrap_previous(&mut self) {
        self.given_i_see_slide(Looping, 1);
        self.when_i_press(Looping, "left");
        self.then_i_see_slide(Looping, 4);
    }

    pub(super) fn last(&mut self) {
        self.given_i_see_slide(Controlled, 2);
        self.when_i_click(Last);
        self.then_i_see_slide(Controlled, 3);
    }

    pub(super) fn first(&mut self) {
        self.given_i_see_slide(Controlled, 2);
        self.when_i_click(Last);
        self.then_i_see_slide(Controlled, 3);
        self.when_i_click(First);
        self.then_i_see_slide(Controlled, 1);
    }

    pub(super) fn row_end(&mut self) {
        self.given_i_see_slide(Multiple, 1);
        self.when_i_click(Arrow(Multiple, true));
        self.then_i_see_slide(Multiple, 2);
        self.when_i_click(Arrow(Multiple, true));
        self.then_i_see_slide(Multiple, 3);
        self.when_i_try_the_disabled_arrow(Multiple, true);
        self.then_i_see_slide(Multiple, 3);
    }

    pub(super) fn row_back(&mut self) {
        self.given_i_see_slide(Multiple, 1);
        self.when_i_click(Arrow(Multiple, true));
        self.then_i_see_slide(Multiple, 2);
        self.when_i_click(Arrow(Multiple, true));
        self.then_i_see_slide(Multiple, 3);
        self.when_i_click(Arrow(Multiple, false));
        self.then_i_see_slide(Multiple, 2);
    }

    pub(super) fn ignore_right(&mut self) {
        self.given_i_see_slide(Vertical, 1);
        self.when_i_press(Vertical, "right");
        self.then_i_see_slide(Vertical, 1);
    }

    pub(super) fn ignore_down(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_press(Basic, "down");
        self.then_i_see_slide(Basic, 1);
    }

    pub(super) fn home(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_click(Page(Basic, 3));
        self.then_i_see_slide(Basic, 3);
        self.when_i_press(Basic, "home");
        self.then_i_see_slide(Basic, 1);
    }

    pub(super) fn end(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_press(Basic, "end");
        self.then_i_see_slide(Basic, 3);
    }

    pub(super) fn page_one(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_click(Page(Basic, 3));
        self.then_i_see_slide(Basic, 3);
        self.when_i_click(Page(Basic, 1));
        self.then_i_see_slide(Basic, 1);
    }

    pub(super) fn page_two(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_click(Page(Basic, 2));
        self.then_i_see_slide(Basic, 2);
    }

    pub(super) fn controlled_right(&mut self) {
        self.given_i_see_slide(Controlled, 2);
        self.when_i_press(Controlled, "right");
        self.then_i_see_slide(Controlled, 3);
    }

    pub(super) fn controlled_previous(&mut self) {
        self.given_i_see_slide(Controlled, 2);
        self.when_i_click(Last);
        self.then_i_see_slide(Controlled, 3);
        self.when_i_click(Arrow(Controlled, false));
        self.then_i_see_slide(Controlled, 2);
    }

    pub(super) fn long_drag(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_drag_and_release(Basic, 1, 0.65);
        self.then_i_see_slide(Basic, 2);
    }

    pub(super) fn short_drag(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_drag_and_release(Basic, 1, 0.1);
        self.then_i_see_slide(Basic, 1);
    }

    pub(super) fn previous_arrow(&mut self) {
        self.given_i_see_slide(Looping, 1);
        self.when_i_click(Arrow(Looping, false));
        self.then_i_see_slide(Looping, 4);
    }

    pub(super) fn bounded(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_try_the_disabled_arrow(Basic, false);
        self.then_i_see_slide(Basic, 1);
        self.when_i_click(Arrow(Basic, true));
        self.then_i_see_slide(Basic, 2);
        self.when_i_click(Arrow(Basic, false));
        self.then_i_see_slide(Basic, 1);
        self.when_i_click(Page(Basic, 3));
        self.then_i_see_slide(Basic, 3);
        self.when_i_try_the_disabled_arrow(Basic, true);
        self.then_i_see_slide(Basic, 3);
    }

    pub(super) fn independent_vertical(&mut self) {
        self.given_i_see_slide(Vertical, 1);
        self.when_i_press(Vertical, "end");
        self.then_i_see_slide(Vertical, 2);
        self.then_i_see_slide(Multiple, 1);
        self.then_i_see_slide(Basic, 1);
    }

    pub(super) fn size_xsmall(&mut self) {
        self.given_different_positions_and_size("Medium");
        self.when_i_choose_size("XSmall");
        self.then_size_is("XSmall");
        self.then_positions_survive_the_size_change(20.);
    }

    pub(super) fn size_small(&mut self) {
        self.given_different_positions_and_size("XSmall");
        self.when_i_choose_size("Small");
        self.then_size_is("Small");
        self.then_positions_survive_the_size_change(24.);
    }

    pub(super) fn size_large(&mut self) {
        self.given_different_positions_and_size("Small");
        self.when_i_choose_size("Large");
        self.then_size_is("Large");
        self.then_positions_survive_the_size_change(32.);
    }

    pub(super) fn size_medium(&mut self) {
        self.given_different_positions_and_size("Large");
        self.when_i_choose_size("Medium");
        self.then_size_is("Medium");
        self.then_positions_survive_the_size_change(32.);
    }
}
