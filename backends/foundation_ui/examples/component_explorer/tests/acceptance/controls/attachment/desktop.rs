//! Register one test per visible outcome and delivery mode.

use super::driver::Desktop;
use super::dsl::Steps;
use foundation_core::valtron::valtron_test;

macro_rules! hover_cases {
    ($server:literal, $action:ident, $($name:ident => $card:expr),+ $(,)?) => {
        mod $action {
            use super::*;
            $(
                #[valtron_test]
                async fn $name() {
                    let app = Desktop::open_at_height($server, 2000.).await;
                    Steps(app).$action($card);
                }
            )+
        }
    };
}

macro_rules! removable {
    ($server:literal, $action:ident) => {
        hover_cases!($server, $action,
            image => ROW[0], uploading_image => ROW[1],
            failed_image => ROW[2], oversized_image => ROW[3],
            statement => ROW[4], uploading_statement => ROW[5],
            failed_statement => ROW[6], spreadsheet => ROW[7],
            notes => "lifecycle-pending", assets => "lifecycle-uploading",
            large => "size-large", medium => "size-medium",
            small => "size-small", xsmall => "size-xsmall",
        );
    };
}

macro_rules! cases {
    ($mode:ident, $server:literal, $($case:ident),+ $(,)?) => {
        mod $mode {
            use super::*;
            use super::super::dsl::ROW;
            removable!($server, reveal_remove);
            removable!($server, leave_card);
            hover_cases!($server, without_removal,
                transcript => "lifecycle-processing", report => "lifecycle-complete",
                preview => "preview-card", theme => "custom-file", play => "custom-preview",
            );
            $(
                #[valtron_test]
                async fn $case() {
                    Steps(Desktop::open($server).await).$case();
                }
            )+
        }
    };
}

macro_rules! both {
    ($($case:ident),+ $(,)?) => {
        cases!(local, false, $($case),+);
        cases!(in_process_server, true, $($case),+);
    };
}

both!(
    open_attachment,
    retry_photo,
    retry_statement,
    inspect_size_error,
    read_lifecycle,
    choose_open,
    read_sizes,
    custom_style,
    complete_row,
    third_image,
    fourth_image,
    spreadsheet,
    remove_image,
    compare_progress,
    preview_metadata,
    click_preview,
    play_overlay,
    failed_statement,
    size_metadata,
    headings,
    page_description,
    upload_rings,
);
