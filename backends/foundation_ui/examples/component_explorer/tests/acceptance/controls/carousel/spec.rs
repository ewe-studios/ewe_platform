//! Run the same Carousel scenarios on either delivery mode.
use super::{
    dsl::Steps,
    protocol::{Gallery, Navigation::*, Section::*},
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
        self.when_i_press(Vertical, Up);
        self.then_i_see_slide(Vertical, 1);
    }

    pub(super) fn vertical_lower_bound(&mut self) {
        self.given_i_see_slide(Vertical, 1);
        self.when_i_press(Vertical, End);
        self.then_i_see_slide(Vertical, 2);
        self.when_i_press(Vertical, Down);
        self.then_i_see_slide(Vertical, 2);
    }

    pub(super) fn vertical_home(&mut self) {
        self.given_i_see_slide(Vertical, 1);
        self.when_i_press(Vertical, End);
        self.then_i_see_slide(Vertical, 2);
        self.when_i_press(Vertical, Home);
        self.then_i_see_slide(Vertical, 1);
    }

    pub(super) fn vertical_up_from_end(&mut self) {
        self.given_i_see_slide(Vertical, 1);
        self.when_i_press(Vertical, End);
        self.then_i_see_slide(Vertical, 2);
        self.when_i_press(Vertical, Up);
        self.then_i_see_slide(Vertical, 1);
    }

    pub(super) fn multiple_end(&mut self) {
        self.given_i_see_slide(Multiple, 1);
        self.when_i_press(Multiple, End);
        self.then_i_see_slide(Multiple, 3);
    }

    pub(super) fn multiple_right_bound(&mut self) {
        self.given_i_see_slide(Multiple, 1);
        self.when_i_press(Multiple, End);
        self.then_i_see_slide(Multiple, 3);
        self.when_i_press(Multiple, Right);
        self.then_i_see_slide(Multiple, 3);
    }

    pub(super) fn multiple_left(&mut self) {
        self.given_i_see_slide(Multiple, 1);
        self.when_i_press(Multiple, End);
        self.then_i_see_slide(Multiple, 3);
        self.when_i_press(Multiple, Left);
        self.then_i_see_slide(Multiple, 2);
    }

    pub(super) fn pointer_then_left(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_return_with_left();
        self.then_the_pointer_had_selected_two();
        self.then_i_see_slide(Basic, 1);
    }

    pub(super) fn space_on_next(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_activate_next_with_space();
        self.then_next_keeps_focus();
        self.then_i_see_slide(Basic, 2);
    }

    pub(super) fn repeat_page(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_choose(Basic, Page(2));
        self.then_i_see_slide(Basic, 2);
        self.when_i_choose(Basic, Page(2));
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
        self.when_i_press(Vertical, End);
        self.then_i_see_slide(Vertical, 2);
        self.when_i_scroll_vertically();
        self.then_the_page_moves_down();
        self.then_i_see_slide(Vertical, 2);
    }

    pub(super) fn keep_scroll(&mut self) {
        self.given_i_see_slide(Vertical, 1);
        self.when_i_scroll_vertically();
        self.then_the_page_stays_still();
        self.then_i_see_slide(Vertical, 2);
    }

    pub(super) fn cancel_scroll(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_cancel_the_swipe();
        self.then_the_swipe_was_active_without_page_travel();
        self.then_i_see_slide(Basic, 1);
    }

    pub(super) fn wheel_pair(&mut self) {
        self.given_i_see_slide(Multiple, 1);
        self.when_i_scroll_twice();
        self.then_i_see_slide(Multiple, 2);
    }

    pub(super) fn vertical_wheel_next(&mut self) {
        self.given_i_see_slide(Vertical, 1);
        self.when_i_wheel(Vertical, WheelNext);
        self.then_the_wheel_was_consumed(true);
        self.then_i_see_slide(Vertical, 2);
    }

    pub(super) fn vertical_wheel_previous(&mut self) {
        self.given_i_see_slide(Vertical, 1);
        self.when_i_wheel(Vertical, WheelNext);
        self.then_the_wheel_was_consumed(true);
        self.then_i_see_slide(Vertical, 2);
        self.when_i_wheel(Vertical, WheelPrevious);
        self.then_the_wheel_was_consumed(true);
        self.then_i_see_slide(Vertical, 1);
    }

    pub(super) fn horizontal_wheel_next(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_wheel(Basic, WheelNext);
        self.then_the_wheel_was_consumed(true);
        self.then_i_see_slide(Basic, 2);
    }

    pub(super) fn horizontal_wheel_previous(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_wheel(Basic, WheelNext);
        self.then_the_wheel_was_consumed(true);
        self.then_i_see_slide(Basic, 2);
        self.when_i_wheel(Basic, WheelPrevious);
        self.then_the_wheel_was_consumed(true);
        self.then_i_see_slide(Basic, 1);
    }

    pub(super) fn horizontal_wheel_cross_axis_ignored(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_wheel(Basic, WheelCrossAxis);
        self.then_the_wheel_was_consumed(false);
        self.then_i_see_slide(Basic, 1);
    }

    pub(super) fn horizontal_wheel_diagonal_cross_axis_ignored(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_wheel(Basic, WheelDiagonalCrossAxis);
        self.then_the_wheel_was_consumed(false);
        self.then_i_see_slide(Basic, 1);
    }

    pub(super) fn vertical_wheel_cross_axis_ignored(&mut self) {
        self.given_i_see_slide(Vertical, 1);
        self.when_i_wheel(Vertical, WheelCrossAxis);
        self.then_the_wheel_was_consumed(false);
        self.then_i_see_slide(Vertical, 1);
    }

    pub(super) fn vertical_wheel_boundary_passes_scroll(&mut self) {
        self.given_i_see_slide(Vertical, 1);
        self.when_i_choose(Vertical, Next);
        self.then_i_see_slide(Vertical, 2);
        self.when_i_wheel(Vertical, WheelNext);
        self.then_the_wheel_was_consumed(false);
        self.then_i_see_slide(Vertical, 2);
    }

    pub(super) fn drag_below_threshold(&mut self) {
        self.given_i_see_slide(Looping, 1);
        self.when_i_release_a_drag(Looping, DragRight(20));
        self.then_the_slide_tracks_my_drag(DragRight(20));
        self.then_i_see_slide(Looping, 1);
    }

    pub(super) fn drag_wrap_previous(&mut self) {
        self.given_i_see_slide(Looping, 1);
        self.when_i_release_a_drag(Looping, DragRight(25));
        self.then_the_slide_tracks_my_drag(DragRight(25));
        self.then_i_see_slide(Looping, 4);
    }

    pub(super) fn drag_wrap_next(&mut self) {
        self.given_i_see_slide(Looping, 1);
        self.when_i_press(Looping, End);
        self.then_i_see_slide(Looping, 4);
        self.when_i_release_a_drag(Looping, DragLeft(25));
        self.then_the_slide_tracks_my_drag(DragLeft(25));
        self.then_i_see_slide(Looping, 1);
    }

    pub(super) fn repeat_last(&mut self) {
        self.given_i_see_slide(Controlled, 2);
        self.when_i_choose(Controlled, Last);
        self.then_i_see_slide(Controlled, 3);
        self.when_i_choose(Controlled, Last);
        self.then_i_see_slide(Controlled, 3);
    }

    pub(super) fn controlled_drag(&mut self) {
        self.given_i_see_slide(Controlled, 2);
        self.when_i_release_a_drag(Controlled, DragLeft(65));
        self.then_the_slide_tracks_my_drag(DragLeft(65));
        self.then_i_see_slide(Controlled, 3);
    }

    pub(super) fn reduced_motion(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_choose(Basic, Page(3));
        self.then_i_see_slide(Basic, 3);
    }

    pub(super) fn reopen_large(&mut self) {
        self.given_i_see_slide(Custom, 1);
        self.when_i_choose(Custom, Next);
        self.then_i_see_slide(Custom, 2);
        self.given_i_choose_large_from_medium();
        self.when_i_reopen_size();
        self.then_large_padding_is_visible();
    }

    pub(super) fn right(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_press(Basic, Right);
        self.then_i_see_slide(Basic, 2);
    }

    pub(super) fn left(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_press(Basic, Right);
        self.then_i_see_slide(Basic, 2);
        self.when_i_press(Basic, Left);
        self.then_i_see_slide(Basic, 1);
    }

    pub(super) fn third(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_choose(Basic, Page(3));
        self.then_i_see_slide(Basic, 3);
    }

    pub(super) fn forward(&mut self) {
        self.given_i_see_slide(Custom, 1);
        self.when_i_choose(Custom, Next);
        self.then_i_see_slide(Custom, 2);
    }

    pub(super) fn back(&mut self) {
        self.given_i_see_slide(Custom, 1);
        self.when_i_choose(Custom, Next);
        self.then_i_see_slide(Custom, 2);
        self.when_i_choose(Custom, Previous);
        self.then_i_see_slide(Custom, 1);
    }

    pub(super) fn row_next(&mut self) {
        self.given_i_see_slide(Multiple, 1);
        self.when_i_choose(Multiple, Next);
        self.then_i_see_slide(Multiple, 2);
    }

    pub(super) fn down(&mut self) {
        self.given_i_see_slide(Vertical, 1);
        self.when_i_press(Vertical, Down);
        self.then_i_see_slide(Vertical, 2);
    }

    pub(super) fn vertical_next(&mut self) {
        self.given_i_see_slide(Vertical, 1);
        self.when_i_choose(Vertical, Next);
        self.then_i_see_slide(Vertical, 2);
    }

    pub(super) fn vertical_previous(&mut self) {
        self.given_i_see_slide(Vertical, 1);
        self.when_i_choose(Vertical, Next);
        self.then_i_see_slide(Vertical, 2);
        self.when_i_choose(Vertical, Previous);
        self.then_i_see_slide(Vertical, 1);
    }

    pub(super) fn up(&mut self) {
        self.given_i_see_slide(Vertical, 1);
        self.when_i_press(Vertical, Down);
        self.then_i_see_slide(Vertical, 2);
        self.when_i_press(Vertical, Up);
        self.then_i_see_slide(Vertical, 1);
    }

    pub(super) fn wrap_next(&mut self) {
        self.given_i_see_slide(Looping, 1);
        self.when_i_press(Looping, End);
        self.then_i_see_slide(Looping, 4);
        self.when_i_choose(Looping, Next);
        self.then_i_see_slide(Looping, 1);
    }

    pub(super) fn wrap_previous(&mut self) {
        self.given_i_see_slide(Looping, 1);
        self.when_i_press(Looping, Left);
        self.then_i_see_slide(Looping, 4);
    }

    pub(super) fn last(&mut self) {
        self.given_i_see_slide(Controlled, 2);
        self.when_i_choose(Controlled, Last);
        self.then_i_see_slide(Controlled, 3);
    }

    pub(super) fn first(&mut self) {
        self.given_i_see_slide(Controlled, 2);
        self.when_i_choose(Controlled, Last);
        self.then_i_see_slide(Controlled, 3);
        self.when_i_choose(Controlled, First);
        self.then_i_see_slide(Controlled, 1);
    }

    pub(super) fn row_end(&mut self) {
        self.given_i_see_slide(Multiple, 1);
        self.when_i_choose(Multiple, Next);
        self.then_i_see_slide(Multiple, 2);
        self.when_i_choose(Multiple, Next);
        self.then_i_see_slide(Multiple, 3);
        self.when_i_choose(Multiple, TryNext);
        self.then_the_move_is_rejected();
        self.then_i_see_slide(Multiple, 3);
    }

    pub(super) fn row_back(&mut self) {
        self.given_i_see_slide(Multiple, 1);
        self.when_i_choose(Multiple, Next);
        self.then_i_see_slide(Multiple, 2);
        self.when_i_choose(Multiple, Next);
        self.then_i_see_slide(Multiple, 3);
        self.when_i_choose(Multiple, Previous);
        self.then_i_see_slide(Multiple, 2);
    }

    pub(super) fn ignore_right(&mut self) {
        self.given_i_see_slide(Vertical, 1);
        self.when_i_press(Vertical, Right);
        self.then_i_see_slide(Vertical, 1);
    }

    pub(super) fn ignore_down(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_press(Basic, Down);
        self.then_i_see_slide(Basic, 1);
    }

    pub(super) fn home(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_choose(Basic, Page(3));
        self.then_i_see_slide(Basic, 3);
        self.when_i_press(Basic, Home);
        self.then_i_see_slide(Basic, 1);
    }

    pub(super) fn end(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_press(Basic, End);
        self.then_i_see_slide(Basic, 3);
    }

    pub(super) fn page_one(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_choose(Basic, Page(3));
        self.then_i_see_slide(Basic, 3);
        self.when_i_choose(Basic, Page(1));
        self.then_i_see_slide(Basic, 1);
    }

    pub(super) fn page_two(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_choose(Basic, Page(2));
        self.then_i_see_slide(Basic, 2);
    }

    pub(super) fn controlled_right(&mut self) {
        self.given_i_see_slide(Controlled, 2);
        self.when_i_press(Controlled, Right);
        self.then_i_see_slide(Controlled, 3);
    }

    pub(super) fn controlled_previous(&mut self) {
        self.given_i_see_slide(Controlled, 2);
        self.when_i_choose(Controlled, Last);
        self.then_i_see_slide(Controlled, 3);
        self.when_i_choose(Controlled, Previous);
        self.then_i_see_slide(Controlled, 2);
    }

    pub(super) fn long_drag(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_release_a_drag(Basic, DragLeft(65));
        self.then_the_slide_tracks_my_drag(DragLeft(65));
        self.then_i_see_slide(Basic, 2);
    }

    pub(super) fn short_drag(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_release_a_drag(Basic, DragLeft(10));
        self.then_the_slide_tracks_my_drag(DragLeft(10));
        self.then_i_see_slide(Basic, 1);
    }

    pub(super) fn previous_arrow(&mut self) {
        self.given_i_see_slide(Looping, 1);
        self.when_i_choose(Looping, Previous);
        self.then_i_see_slide(Looping, 4);
    }

    pub(super) fn bounded(&mut self) {
        self.given_i_see_slide(Basic, 1);
        self.when_i_choose(Basic, TryPrevious);
        self.then_the_move_is_rejected();
        self.then_i_see_slide(Basic, 1);
        self.when_i_choose(Basic, Next);
        self.then_i_see_slide(Basic, 2);
        self.when_i_choose(Basic, Previous);
        self.then_i_see_slide(Basic, 1);
        self.when_i_choose(Basic, Page(3));
        self.then_i_see_slide(Basic, 3);
        self.when_i_choose(Basic, TryNext);
        self.then_the_move_is_rejected();
        self.then_i_see_slide(Basic, 3);
    }

    pub(super) fn independent_vertical(&mut self) {
        self.given_i_see_slide(Vertical, 1);
        self.when_i_press(Vertical, End);
        self.then_i_see_slide(Vertical, 2);
        self.then_i_see_slide(Multiple, 1);
        self.then_i_see_slide(Basic, 1);
    }

    pub(super) fn size_xsmall(&mut self) {
        self.given_different_positions_and_size("Medium");
        self.when_i_choose_size("XSmall");
        self.then_size_is("XSmall");
        self.then_positions_survive_the_size_change();
    }

    pub(super) fn size_small(&mut self) {
        self.given_different_positions_and_size("XSmall");
        self.when_i_choose_size("Small");
        self.then_size_is("Small");
        self.then_positions_survive_the_size_change();
    }

    pub(super) fn size_large(&mut self) {
        self.given_different_positions_and_size("Small");
        self.when_i_choose_size("Large");
        self.then_size_is("Large");
        self.then_positions_survive_the_size_change();
    }

    pub(super) fn size_medium(&mut self) {
        self.given_different_positions_and_size("Large");
        self.when_i_choose_size("Medium");
        self.then_size_is("Medium");
        self.then_positions_survive_the_size_change();
    }
}
