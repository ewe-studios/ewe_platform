//! Register the same specification with a fresh fixture per case.
macro_rules! examples {
    ($mode:ident, $server:literal, $($name:ident),+ $(,)?) => {
        mod $mode {
            use super::super::{dsl::Steps, infra::drivers::desktop::Fixture, spec};
            use foundation_core::valtron::valtron_test;
            $(
                #[valtron_test]
                async fn $name() {
                    let mut fixture = Fixture::new($server).await;
                    spec::$name(&mut Steps::new(fixture.driver()));
                }
            )+
        }
    };
}
macro_rules! both {
    ($($name:ident),+ $(,)?) => {
        examples!(desktop_local,false,$($name),+);
        examples!(desktop_in_process_server,true,$($name),+);
    };
}
both!(
    open_color_picker,
    choose_theme_swatch,
    click_field_text,
    reopen_from_caret,
    choose_form_swatch,
    resize_controls,
    read_page_description,
    read_headings,
    check_reading_order,
    measure_section_frames,
    inspect_blank_field,
    open_blank_field,
    switch_blank_to_hsla,
    hover_red,
    dismiss_red,
    commit_hex,
    reject_invalid_hex,
    choose_empty_field_swatch,
);
