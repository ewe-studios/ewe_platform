//! Register the same examples for each desktop delivery mode.
macro_rules! examples {
    ($mode:ident, $server:literal, $($name:ident),+ $(,)?) => {
        mod $mode {
            use super::super::{driver::Gallery, spec, steps::Steps};
            use foundation_core::valtron::valtron_test;
            $(
                #[valtron_test]
                async fn $name() {
                    spec::$name(&mut Steps::new(Gallery::preview($server).await));
                }
            )+
        }
    };
}
macro_rules! both {
    ($($name:ident),+ $(,)?) => {
        examples!(desktop_local, false, $($name),+);
        examples!(desktop_in_process_server, true, $($name),+);
    };
}
both!(
    open_combobox,
    open_frameworks,
    mixed_case_search,
    confirm_match,
    add_remix,
    open_groups,
    choose_tea,
    reject_bananas,
    choose_healthcare,
    custom_mark,
    read_universities,
    custom_trigger,
    remove_badge,
    reject_third,
    release_slot,
    pinned_choices,
    featured,
    selected_featured,
    read_overflow,
    remove_count,
    page_description,
    headings,
    initial_groups,
    reject_coffee,
    keyboard_astro,
    empty_university,
    new_university,
    summaries,
    escape_keeps_astro,
    disabled_order,
    reject_grouped_broccoli,
    create_north_campus,
    education_icon,
    highlight_broccoli,
    return_on_broccoli,
    confirm_spinach,
    palette_nuxt,
    maximum_search,
    pinned_search,
    rich_search,
    maximum_nextjs,
    reopen_pinned,
    promote_overflow,
    remove_count_angular,
    fruit_heading,
    vegetable_heading,
    beverage_heading,
    match_broccoli,
    match_coffee,
    child_match_wins,
    popup_reduced_motion,
    popup_motion,
    outside_click_dismisses
);
