use super::super::protocol::{Column, Controls, GroupEnd, MenuItem, Paint, Renderer, Size, Strip};
use super::AvatarDsl;
#[derive(Default)]
pub(super) struct Measurements {
    original: Option<String>,
    current: Option<String>,
    remove_visible: bool,
    controls: Option<Controls>,
    column: Option<Column>,
    paint: Option<Paint>,
    options: Option<(usize, [MenuItem; 4])>,
    strip: Option<Strip>,
    end: Option<Strip>,
    start: Option<Strip>,
}
impl<D: Renderer> AvatarDsl<'_, D> {
    pub(in super::super) fn when_i_identify_jason(&mut self) {
        self.when_i_read_the_portrait_examples();
        self.read.evidence.original = self.driver.portrait_source();
    }
    pub(in super::super) fn then_jason_uses_the_original_file(&self) {
        self.then_jason_has_a_portrait();
        assert!(
            self.read
                .evidence
                .original
                .as_ref()
                .is_some_and(|file| file.ends_with("avatar-jason.png"))
        );
    }
    pub(in super::super) fn when_i_return_to_the_preview(&mut self) {
        self.read.portrait = Some(self.driver.visit_preview());
        self.read.evidence.remove_visible = self.driver.preview_remove_visible();
    }
    pub(in super::super) fn then_remove_is_in_view(&self) {
        assert!(self.read.evidence.remove_visible);
    }
    pub(in super::super) fn when_i_reopen_avatar(&mut self) {
        self.when_i_open_avatar();
        self.when_i_check_the_image_source();
    }
    pub(in super::super) fn when_i_check_the_image_source(&mut self) {
        self.read.evidence.current = self.driver.portrait_source();
    }
    pub(in super::super) fn then_the_original_source_returns(&self) {
        assert_eq!(self.read.evidence.original, self.read.evidence.current);
    }
    pub(in super::super) fn when_i_focus_restore(&mut self) {
        self.read.portrait = Some(self.driver.focus_restore());
    }
    pub(in super::super) fn then_restore_is_focused(&self) {
        assert!(self.portrait().control_has_focus);
    }

    pub(in super::super) fn when_i_try_each_preview_action_on_a_phone(&mut self) {
        self.driver.show_narrow_preview();
        self.read.evidence.controls = Some(self.driver.preview_controls());
    }
    pub(in super::super) fn then_all_preview_actions_fit_and_reset_restores_the_image(&self) {
        let controls = self.read.evidence.controls.as_ref().expect("Read controls");
        assert_eq!(controls.inside, [true; 3]);
        assert!(controls.restored);
    }
    pub(in super::super) fn when_i_measure_the_examples(&mut self) {
        self.read.evidence.column = Some(self.driver.measure_column());
    }
    pub(in super::super) fn then_the_column_fits(&self) {
        let measured = self.read.evidence.column.as_ref().expect("Measure column");
        assert!(measured.inside_window);
        assert!(measured.menu_inset.abs() <= 1.);
        for row in &measured.rows {
            assert!(row.vertical_gaps.iter().all(|g| *g >= 0.));
            assert!(row.width_difference.abs() <= 1.);
            assert!(row.left_offsets.iter().all(|offset| offset.abs() <= 1.));
            assert!(row.right_overflow.iter().all(|extent| *extent <= 1.));
            assert!(row.side_gaps.iter().all(|gap| *gap >= 0.));
            assert!((row.side_gaps[0] - row.side_gaps[1]).abs() <= 2.);
        }
    }
    pub(in super::super) fn then_the_column_matches_the_reference(&self) {
        let measured = self.read.evidence.column.as_ref().expect("Measure column");
        let reference = [
            (271., 83.),
            (440., 83.),
            (609., 150.),
            (846., 134.),
            (1067., 134.),
        ];
        for (row, (y, height)) in measured.rows.iter().zip(reference) {
            assert!((row.left - 271.).abs() <= 2.);
            assert!((row.width - 854.).abs() <= 2.);
            assert!((row.height - height).abs() <= 2.);
            assert!((row.top - y).abs() <= 4.);
            assert!((row.heading - (y - 47.)).abs() <= 7.);
            assert!((row.help - (y - 24.)).abs() <= 7.);
        }
    }
    pub(in super::super) fn when_i_compare_the_size_choices(&mut self) {
        let details = self.driver.read_menu();
        self.read.menu = Some(details.menu);
        self.read.evidence.options = Some((details.item_count, details.items));
    }
    pub(in super::super) fn then_the_menu_identifies(&self, size: Size) {
        self.then_menu_matches(size);
        let (count, items) = self
            .read
            .evidence
            .options
            .as_ref()
            .expect("Read size choices");
        assert_eq!(*count, 4);
        for (item, entry) in
            items
                .iter()
                .zip([Size::ExtraSmall, Size::Small, Size::Medium, Size::Large])
        {
            let active = entry == size;
            assert!((item.inset - 9.).abs() <= 1.);
            assert_eq!(item.mark.as_deref(), active.then_some("✓"));
            assert_eq!(item.selection, Some(active));
            assert_eq!(
                item.toggle.as_deref(),
                Some(if active { "True" } else { "False" })
            );
        }
    }
    pub(in super::super) fn when_i_inspect_the_portrait_style(&mut self) {
        self.when_i_compare_rows();
        self.read.evidence.paint = Some(self.driver.read_paint());
    }
    fn paint(&self) -> &Paint {
        self.read
            .evidence
            .paint
            .as_ref()
            .expect("Read portrait appearance")
    }
    pub(in super::super) fn then_only_the_round_custom_portrait_has_a_shadow(&self) {
        let paint = self.paint();
        assert_eq!(paint.square_shadows, 0);
        assert_eq!(paint.custom_loaded, [true; 2]);
        assert_eq!(paint.custom_borders, [true; 2]);
        assert_eq!(paint.shadows.len(), 2);
        for (blur, width) in [(3., 100.), (2., 98.)] {
            let layer = paint
                .shadows
                .iter()
                .find(|s| (s.blur - blur).abs() < f32::EPSILON)
                .expect("Match the shadow blur");
            assert!(layer.below > 0.);
            assert_eq!(layer.corner, 50.);
            assert!(layer.offset[0].abs() <= layer.pixel);
            assert!((layer.offset[1] - 1.).abs() <= layer.pixel);
            assert!((layer.width - width).abs() <= layer.pixel);
            assert!((layer.opacity - 0.1).abs() < 0.001);
        }
    }
    pub(in super::super) fn then_the_rows_follow_the_size(&self, size: Size) {
        self.then_the_menu_identifies(size);
        self.then_size_matches(size);
        self.then_only_the_round_custom_portrait_has_a_shadow();
        let (diameter, overlap) = match size {
            Size::ExtraSmall => (16., 4.8),
            Size::Small => (24., 7.2),
            Size::Medium => (48., 14.),
            Size::Large => (80., 24.),
        };
        let paint = self.paint();
        assert!((paint.spans[0] - (3. * diameter - 2. * overlap)).abs() <= 1.);
        assert!((paint.spans[1] - (6. * diameter - 4. * overlap + 4.)).abs() <= 1.);
        assert!((paint.row_gap - 20.).abs() <= 1.);
        let groups = self.groups();
        assert!((groups.row_centers[0] - groups.row_centers[1]).abs() <= 1.);
        self.then_the_rows_match_kit_spacing();
    }
    pub(in super::super) fn then_the_circles_are_complete(&self) {
        let paint = self.paint();
        assert_eq!(paint.members.len(), 8);
        for face in &paint.members {
            assert!(!face.overlaps);
            assert_eq!(face.area, face.full_area);
        }
        self.then_the_groups_are_centered_and_overlap();
    }
    pub(in super::super) fn then_the_icons_stay_inside_the_portraits(&self) {
        assert_eq!(self.paint().icon_containment, [true; 2]);
        self.then_the_rows_match_kit_spacing();
    }
    pub(in super::super) fn when_i_inspect_the_large_group(&mut self) {
        self.read.evidence.strip = Some(self.driver.inspect_strip());
    }
    pub(in super::super) fn then_the_group_starts_at_the_first_portrait(&self) {
        let strip = self
            .read
            .evidence
            .strip
            .as_ref()
            .expect("Read first portrait");
        assert!(strip.within_window);
        assert_eq!(strip.diameter, [80.; 2]);
        assert!(strip.first_inside);
        assert!(strip.trailing_overflow > 0.);
    }
    pub(in super::super) fn when_i_scroll_to_the_end(&mut self) {
        self.read.evidence.end = Some(self.driver.scroll_group(GroupEnd::End));
    }
    pub(in super::super) fn when_i_scroll_to_the_start(&mut self) {
        self.read.evidence.start = Some(self.driver.scroll_group(GroupEnd::Start));
    }
    pub(in super::super) fn then_the_ellipsis_is_in_view(&self) {
        let end = self.read.evidence.end.as_ref().expect("Read the end");
        assert!(end.last_inside);
        assert_eq!(
            end.last_top,
            self.read.evidence.strip.as_ref().unwrap().first_top
        );
    }
    pub(in super::super) fn then_the_first_portrait_is_back_in_view(&self) {
        let start = self.read.evidence.start.as_ref().expect("Read the start");
        assert!(start.first_inside);
        assert_eq!(
            start.first_top,
            self.read.evidence.strip.as_ref().unwrap().first_top
        );
    }
}
