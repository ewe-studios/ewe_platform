//! Register the renderer scenarios under their existing test names.
use foundation_core::valtron::valtron_test;
macro_rules! register{
 ($($case:ident),+ $(,)?)=>{ $(#[valtron_test] async fn $case(){crate::avatar::desktop::$case().await;})+ };
}
register!(
    portrait_image_source_and_accessibility_roles_survive_the_gallery_round_trip,
    group_portraits_resolve_and_hidden_parts_have_no_bounds,
    standard_portraits_change_bounds_and_custom_portraits_stay_fixed,
    earlier_circles_paint_over_the_following_portraits,
    fallback_icons_paint_the_kit_user_and_building_outlines,
    custom_portraits_keep_their_corners_and_border,
    avatar_detail_keeps_the_kit_sections_in_order,
    narrow_avatar_preview_keeps_the_portrait_controls_available,
    first_avatar_view_matches_the_reference_column,
    narrow_avatar_detail_keeps_all_five_examples_inside_the_window,
    narrow_large_avatar_group_scrolls_to_both_ends,
);
