use super::{
    driver::{menu, Desktop},
    dsl::Editor,
    protocol::Tab::*,
    spec::exact_menu,
};
use foundation_core::valtron::valtron_test;

macro_rules! cases {
    ($($name:ident => $method:ident($($arg:expr),*)),* $(,)?) => {
        $(
            #[valtron_test]
            async fn $name() {
                Editor(Desktop::open(SERVER, 1141.).await).$method($($arg),*);
            }
        )*
    };
}
macro_rules! suite {
    ($module:ident, $server:literal) => {
        mod $module {
            use super::*;
            const SERVER: bool = $server;
            cases!(
                toolbar_and_code => layout(),
                code_and_options_bounds => reference_bounds(),
                paste_selected_value => paste_progress(),
                append_comment => comment(),
                fold_and_reopen_line_nine => fold_function(),
                select_only_the_comment => select_comment(),
                tracked_rows_after_insertion => shift_marked_rows(),
                page_description => description(),
                original_options => menu_checks("font-default", "font-size-13", "highlight-prefix", false),
                undo_after_resize => history(),
                selection_survives_tabs => selection(),
                separate_drafts => decoration_edits(),
                readonly_code => readonly(Code),
                readonly_marks => readonly(Decorations),
                readonly_query => readonly(Completions),
                font_changes => fonts(),
                copy_without_line_numbers => clipboard(),
                four_space_indent => indentation(),
                right_arrow => caret(),
                replace_search_result => find(),
                refresh_open_menu => change_mode(),
                escape_keeps_query => cancel(),
                no_match_dismisses_list => unmatched(),
                accept_first => accept(&[], "flag"),
                down_selects_second => accept(&["down"], "catalog"),
                up_returns_to_first => accept(&["down", "up"], "dialog_log"),
                pointer_accepts_once => accept(&[], "catalog"),
            );
            #[valtron_test]
            async fn options_order() {
                exact_menu(&menu(SERVER).await);
            }
            #[valtron_test]
            async fn query_matrix() {
                for (mode, query, words) in [
                    ("prefix", "FL", &["flag"][..]),
                    ("prefix", "log", &[]),
                    ("contains", "fl", &["flag"]),
                    ("contains", "FL", &["flag"]),
                    ("contains", "log", &["dialog_log", "catalog"]),
                    ("contains", "LOG", &["dialog_log", "catalog"]),
                    ("characters", "fl", &["flag", "profile", "file_loader", "fallback"]),
                    ("characters", "LOG", &["dialog_log", "catalog"]),
                    ("prefix", "zzz", &[]),
                    ("contains", "zzz", &[]),
                    ("characters", "zzz", &[])
                ] {
                    let mut editor = Editor(Desktop::open(SERVER, 1141.).await);
                    editor.query(mode, query);
                    editor.matches(words);
                }
            }
        }
    };
}
suite!(desktop_local, false);
suite!(desktop_in_process_server, true);
