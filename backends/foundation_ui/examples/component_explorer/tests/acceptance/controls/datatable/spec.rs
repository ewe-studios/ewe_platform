//! Define each trigger beside the expected result and replay its prerequisites.

use super::{
    dsl::{DataTableSteps, Example},
    protocol::DataTablePanel,
};

pub(super) struct DataTableSpec<'a, D> {
    driver: &'a mut D,
}

impl<'a, D: DataTablePanel> DataTableSpec<'a, D> {
    pub(super) fn new(driver: &'a mut D) -> Self {
        Self { driver }
    }

    pub(super) async fn act_and_observe(&mut self, example: &Example, name: &str) {
        let index = example
            .steps
            .iter()
            .position(|step| step.name == Some(name))
            .expect("Find the named example");
        let (prior, remaining) = example.steps.split_at(index);
        let step = &remaining[0];
        let mut dsl = DataTableSteps::new(self.driver);
        dsl.given(example, prior).await;
        let result = dsl.when(step).await;
        dsl.then(step.then, result).await;
    }
}

// An underscore marks a Given step with no separate registered case.
macro_rules! datatable_examples {
    ($register:ident) => {
        use $crate::datatable::{
            dsl::{
                Csv,
                Observation::{
                    EmptyExport, ErrorContains, ExportMatches, ExportUnchanged, FilePrecedes,
                    FocusAccepted, SaveText, Selected, Text, TextChanged, TextContains, Visible,
                },
            },
            protocol::{
                Action::{
                    ClickFile, Enter, Focus, Key as Press, RestoreFileViewport, ScrollFiles,
                    ScrollStockToRecord, SecondaryClickStockRecord, WheelFiles,
                },
                Area::{Detail as Main, Preview},
                Control,
                FileRecord::{Brief, Guide, Notes, Task},
                FileScroll,
                HeaderHeight,
                Jump,
                Key,
                Menu,
                Report::{FileBatches, SelectedFile, StockRange, StockTotal, StockValue},
                RowSize,
                Setting,
                StockTarget::{
                    Cell, ContextDetail, ContextSize48, Control as Command, ExtraColumns,
                    GroupHeaders, Header, Jump as Go, Menu as Open, Record, RowCount, RowHeader,
                    Setting as Option, Size,
                },
                Target::{Back, Detail, File, FileLoadMore, FileReset, FileSort, Stock},
                WheelDirection,
            },
        };

        $register! {
            FILE_SORT_AND_WHEEL(Catalog, []) {
                opening_detail_shows_four_stock_rows_and_columns => Enter(Detail), [Text(StockRange, "Current · rows 0–3 · columns 1–4"), FilePrecedes(Brief, Notes)],
                _ => ClickFile(Notes), [],
                sorting_file_titles_moves_the_selected_notes_record => Enter(FileSort), [FilePrecedes(Notes, Brief), Selected(File(Main, Notes), true), Selected(File(Main, Brief), false), Text(SelectedFile, "Selected: Notes"), Text(FileBatches, "One batch loaded")],
                _ => WheelFiles(WheelDirection::Down), [],
                _ => WheelFiles(WheelDirection::Down), [],
                _ => WheelFiles(WheelDirection::Down), [],
                _ => WheelFiles(WheelDirection::Down), [],
                wheeling_to_the_end_appends_one_file_batch => WheelFiles(WheelDirection::Down), [Text(FileBatches, "Two batches loaded")],
                _ => RestoreFileViewport, [],
                _ => WheelFiles(WheelDirection::Up), [],
                _ => WheelFiles(WheelDirection::Up), [],
                _ => WheelFiles(WheelDirection::Up), [],
                _ => WheelFiles(WheelDirection::Up), [],
                wheeling_back_keeps_notes_selected_and_shows_the_sorted_guide => WheelFiles(WheelDirection::Up), [Selected(File(Main, Notes), true), Text(SelectedFile, "Selected: Notes"), FilePrecedes(Guide, Notes)],
                loaded_file_list_rejects_load_more_focus => Focus(FileLoadMore), [FocusAccepted(false)],
                file_reset_clears_the_selection_summary => Enter(FileReset), [Text(SelectedFile, "No selected row")],
                load_more_accepts_focus_after_file_reset => Focus(FileLoadMore), [FocusAccepted(true)],
            }

            FILE_PREVIEW(NarrowPreview, []) {
                _ => Enter(File(Preview, Task(3))), [],
                detail_keeps_the_generated_file_key_and_full_label => Enter(Detail), [Selected(File(Main, Task(3)), true), Text(SelectedFile, "Selected: Task file 3")],
                back_keeps_the_generated_file_selected_in_preview => Enter(Back), [Selected(File(Preview, Task(3)), true)],
            }

            STOCK_SETTINGS(Detail, []) {
                _ => Enter(Stock(Main, Record(1))), [],
                _ => Enter(Stock(Main, Open(Menu::Size))), [],
                larger_stock_size_retains_record_one_and_default_totals => Enter(Stock(Main, Size(RowSize::FortyEight))), [Text(StockTotal, "5,000 rows · 45 columns"), Selected(Stock(Main, Record(1)), true)],
                _ => Enter(Stock(Main, Open(Menu::Header))), [],
                shorter_stock_header_retains_record_one_and_default_totals => Enter(Stock(Main, Header(HeaderHeight::Forty))), [Text(StockTotal, "5,000 rows · 45 columns"), Selected(Stock(Main, Record(1)), true)],
                _ => Enter(Stock(Main, Open(Menu::Rows))), [],
                stock_row_count_reduces_to_one_hundred_without_losing_selection => Enter(Stock(Main, RowCount(100))), [Text(StockTotal, "100 rows · 45 columns"), Selected(Stock(Main, Record(1)), true)],
                _ => Enter(Stock(Main, Open(Menu::Extra))), [],
                four_extra_columns_keep_the_one_hundred_rows_and_selection => Enter(Stock(Main, ExtraColumns(4))), [Text(StockTotal, "100 rows · 49 columns"), Selected(Stock(Main, Record(1)), true)],
            }

            STOCK_NAVIGATION(Detail, []) {
                _ => Enter(Stock(Main, Open(Menu::Go))), [],
                go_to_cell_five_three_shows_and_selects_record_six_column_three => Enter(Stock(Main, Go(Jump::CellAt(5, 3)))), [Selected(Stock(Main, Cell(6, 3)), true), Visible(Stock(Main, Cell(6, 3)), true)],
                _ => Enter(Stock(Main, Open(Menu::Go))), [],
                go_to_cell_ten_seven_shows_and_selects_record_eleven_column_seven => Enter(Stock(Main, Go(Jump::CellAt(10, 7)))), [Selected(Stock(Main, Cell(11, 7)), true), Visible(Stock(Main, Cell(11, 7)), true)],
                _ => Enter(Stock(Main, Open(Menu::Go))), [],
                go_to_bottom_shows_record_five_thousand => Enter(Stock(Main, Go(Jump::Bottom))), [Visible(Stock(Main, Record(5000)), true)],
                _ => Enter(Stock(Main, Open(Menu::Go))), [],
                go_to_top_shows_record_one => Enter(Stock(Main, Go(Jump::Top))), [Visible(Stock(Main, Record(1)), true)],
                _ => Enter(Stock(Main, Record(1))), [],
                up_at_first_record_keeps_selection_without_looping => Press(Key::Up), [Selected(Stock(Main, Record(1)), true)],
                _ => Enter(Stock(Main, Open(Menu::Options))), [],
                _ => Enter(Stock(Main, Option(Setting::Loop))), [],
                _ => Focus(Stock(Main, Record(1))), [FocusAccepted(true)],
                up_at_first_record_wraps_to_last_when_looping => Press(Key::Up), [Selected(Stock(Main, Record(5000)), true)],
                _ => Enter(Stock(Main, Open(Menu::Options))), [],
                clear_selection_removes_the_last_stock_record_mark => Enter(Stock(Main, Option(Setting::Clear))), [Selected(Stock(Main, Record(5000)), false)],
            }

            STOCK_OPTIONS(Detail, []) {
                resize_control_accepts_focus_when_enabled => Focus(Stock(Main, Command(Control::Widen))), [FocusAccepted(true)],
                _ => Enter(Stock(Main, Open(Menu::Options))), [],
                _ => Enter(Stock(Main, Option(Setting::Resize))), [],
                resize_control_rejects_focus_when_disabled => Focus(Stock(Main, Command(Control::Widen))), [FocusAccepted(false)],
                _ => Enter(Stock(Main, Open(Menu::Options))), [],
                _ => Enter(Stock(Main, Option(Setting::Resize))), [],
                order_control_accepts_focus_when_enabled => Focus(Stock(Main, Command(Control::Move))), [FocusAccepted(true)],
                _ => Enter(Stock(Main, Open(Menu::Options))), [],
                _ => Enter(Stock(Main, Option(Setting::Order))), [],
                order_control_rejects_focus_when_disabled => Focus(Stock(Main, Command(Control::Move))), [FocusAccepted(false)],
                _ => Enter(Stock(Main, Open(Menu::Options))), [],
                _ => Enter(Stock(Main, Option(Setting::Order))), [],
                sort_control_accepts_focus_when_enabled => Focus(Stock(Main, Command(Control::Sort))), [FocusAccepted(true)],
                _ => Enter(Stock(Main, Open(Menu::Options))), [],
                _ => Enter(Stock(Main, Option(Setting::Sort))), [],
                sort_control_rejects_focus_when_disabled => Focus(Stock(Main, Command(Control::Sort))), [FocusAccepted(false)],
                _ => Enter(Stock(Main, Open(Menu::Options))), [],
                _ => Enter(Stock(Main, Option(Setting::Sort))), [],
                column_selection_accepts_focus_when_enabled => Focus(Stock(Main, Command(Control::Column))), [FocusAccepted(true)],
                _ => Enter(Stock(Main, Open(Menu::Options))), [],
                _ => Enter(Stock(Main, Option(Setting::Column))), [],
                column_selection_rejects_focus_when_disabled => Focus(Stock(Main, Command(Control::Column))), [FocusAccepted(false)],
                _ => Enter(Stock(Main, Open(Menu::Options))), [],
                _ => Enter(Stock(Main, Option(Setting::Column))), [],
                row_selection_accepts_focus_when_enabled => Focus(Stock(Main, Record(1))), [FocusAccepted(true)],
                _ => Enter(Stock(Main, Open(Menu::Options))), [],
                _ => Enter(Stock(Main, Option(Setting::Row))), [],
                row_selection_rejects_focus_when_disabled => Focus(Stock(Main, Record(1))), [FocusAccepted(false)],
                _ => Enter(Stock(Main, Open(Menu::Options))), [],
                _ => Enter(Stock(Main, Option(Setting::Row))), [],
                cell_selection_accepts_focus_when_enabled => Focus(Stock(Main, Cell(1, 1))), [FocusAccepted(true)],
                _ => Enter(Stock(Main, Open(Menu::Options))), [],
                _ => Enter(Stock(Main, Option(Setting::Cell))), [],
                cell_selection_rejects_focus_when_disabled => Focus(Stock(Main, Cell(1, 1))), [FocusAccepted(false)],
                _ => Enter(Stock(Main, Open(Menu::Options))), [],
                _ => Enter(Stock(Main, Option(Setting::Cell))), [],
                selecting_a_column_marks_its_control => Enter(Stock(Main, Command(Control::Column))), [Selected(Stock(Main, Command(Control::Column)), true)],
                selecting_a_cell_marks_record_one_column_one => Enter(Stock(Main, Cell(1, 1))), [Selected(Stock(Main, Cell(1, 1)), true)],
                _ => Enter(Stock(Main, Command(Control::Widen))), [],
                _ => Enter(Stock(Main, Command(Control::Move))), [],
                _ => Enter(Stock(Main, Open(Menu::Options))), [],
                turning_off_stock_groups_hides_group_headers => Enter(Stock(Main, Option(Setting::Groups))), [Visible(Stock(Main, GroupHeaders), false)],
                _ => Enter(Stock(Main, Open(Menu::Options))), [],
                enabling_stock_row_headers_shows_the_first_index => Enter(Stock(Main, Option(Setting::RowHeader))), [Visible(Stock(Main, RowHeader(1)), true)],
                _ => Enter(Stock(Main, Open(Menu::Options))), [],
                _ => Enter(Stock(Main, Option(Setting::Fixed))), [],
                advancing_unpinned_columns_hides_the_fixed_value => Enter(Stock(Main, Command(Control::Next))), [Visible(Stock(Main, Cell(1, 44)), false), SaveText(StockValue(1, 7))],
                _ => Enter(Stock(Main, Open(Menu::Options))), [],
                refreshing_stock_data_changes_the_visible_value => Enter(Stock(Main, Option(Setting::Refresh))), [TextChanged(StockValue(1, 7))],
                _ => Enter(Stock(Main, Open(Menu::Options))), [],
                _ => Enter(Stock(Main, Option(Setting::Stripes))), [],
                _ => Enter(Stock(Main, Open(Menu::Options))), [],
                starting_stock_loading_hides_the_first_record => Enter(Stock(Main, Option(Setting::Loading))), [Visible(Stock(Main, Record(1)), false)],
                export_rejects_focus_during_stock_loading => Focus(Stock(Main, Command(Control::Export))), [FocusAccepted(false)],
                _ => Enter(Stock(Main, Open(Menu::Options))), [],
                stopping_stock_loading_restores_the_first_record => Enter(Stock(Main, Option(Setting::Loading))), [Visible(Stock(Main, Record(1)), true)],
            }

            STOCK_CONTEXT_AND_LAZY(Detail, []) {
                _ => SecondaryClickStockRecord(1), [],
                _ => Enter(Stock(Main, ContextSize48)), [],
                _ => Focus(Stock(Main, Record(1))), [FocusAccepted(true)],
                _ => Press(Key::ContextMenu), [],
                keyboard_stock_context_detail_selects_the_invoked_record => Enter(Stock(Main, ContextDetail)), [Selected(Stock(Main, Record(1)), true)],
                _ => Enter(Stock(Main, Open(Menu::Options))), [],
                _ => Enter(Stock(Main, Option(Setting::Lazy))), [],
                _ => Enter(Stock(Main, Open(Menu::Go))), [],
                first_stock_lazy_batch_reaches_five_thousand_two_hundred => Enter(Stock(Main, Go(Jump::Bottom))), [Text(StockTotal, "5,200 rows · 45 columns")],
                _ => Enter(Stock(Main, Open(Menu::Go))), [],
                second_stock_lazy_batch_reaches_five_thousand_four_hundred => Enter(Stock(Main, Go(Jump::Bottom))), [Text(StockTotal, "5,400 rows · 45 columns")],
                _ => Enter(Stock(Main, Open(Menu::Go))), [],
                third_stock_lazy_batch_reaches_five_thousand_six_hundred => Enter(Stock(Main, Go(Jump::Bottom))), [Text(StockTotal, "5,600 rows · 45 columns")],
                _ => Enter(Stock(Main, Open(Menu::Go))), [],
                fourth_stock_lazy_batch_reaches_five_thousand_eight_hundred => Enter(Stock(Main, Go(Jump::Bottom))), [Text(StockTotal, "5,800 rows · 45 columns")],
                _ => Enter(Stock(Main, Open(Menu::Go))), [],
                fifth_stock_lazy_batch_reaches_six_thousand => Enter(Stock(Main, Go(Jump::Bottom))), [Text(StockTotal, "6,000 rows · 45 columns")],
                _ => Enter(Stock(Main, Open(Menu::Go))), [],
                further_stock_lazy_request_keeps_six_thousand_and_reports_completion => Enter(Stock(Main, Go(Jump::Bottom))), [Text(StockTotal, "6,000 rows · 45 columns"), TextContains(StockRange, "complete")],
            }

            DETAIL_EXPORT_WITHOUT_DESTINATION(DetailWithoutDestination, []) {
                detail_export_reports_a_missing_destination => Enter(Stock(Main, Command(Control::Export))), [ErrorContains("export directory")],
            }

            DETAIL_EXPORT(DetailWithDestination, []) {
                _ => Enter(Stock(Main, Open(Menu::Rows))), [],
                _ => Enter(Stock(Main, RowCount(100))), [],
                _ => Enter(Stock(Main, Open(Menu::Extra))), [],
                _ => Enter(Stock(Main, ExtraColumns(4))), [],
                _ => Enter(Stock(Main, Command(Control::Move))), [],
                _ => Enter(Stock(Main, Command(Control::Sort))), [],
                _ => Enter(Stock(Main, Open(Menu::Options))), [],
                _ => Enter(Stock(Main, Option(Setting::Loading))), [],
                detail_export_rejects_focus_and_leaves_the_destination_empty_while_loading => Focus(Stock(Main, Command(Control::Export))), [FocusAccepted(false), EmptyExport],
                _ => Enter(Stock(Main, Open(Menu::Options))), [],
                _ => Enter(Stock(Main, Option(Setting::Loading))), [],
                detail_export_writes_current_rows_in_the_current_column_order => Enter(Stock(Main, Command(Control::Export))), [ExportMatches(Csv {
                    record_count: 100,
                    header_start: "ID,Name,Market,Symbol,",
                    header_end: Some("Column 1,Column 2,Column 3,Column 4,Price"),
                    first_record_start: "100,River,SG,RVR.SG,",
                    last_record_start: "1,\"Oak, Inc.\",US,OAK.US,",
                })],
                second_detail_export_reports_conflict_and_keeps_the_first_bytes => Enter(Stock(Main, Command(Control::Export))), [ErrorContains("Existing export"), ExportUnchanged],
            }

            RECORD_FIFTY(Detail, []) {
                _ => Enter(Stock(Main, Open(Menu::Rows))), [],
                _ => Enter(Stock(Main, RowCount(100))), [],
                _ => ScrollStockToRecord(50), [],
                _ => Enter(Stock(Main, Record(50))), [],
                _ => Enter(Stock(Main, Open(Menu::Go))), [],
                going_to_top_hides_record_fifty => Enter(Stock(Main, Go(Jump::Top))), [Visible(Stock(Main, Record(50)), false)],
                returning_to_record_fifty_keeps_it_selected => ScrollStockToRecord(50), [Selected(Stock(Main, Record(50)), true)],
                _ => Focus(Stock(Main, Record(50))), [FocusAccepted(true)],
                down_from_record_fifty_selects_record_fifty_one => Press(Key::Down), [Selected(Stock(Main, Record(51)), true)],
                reverse_stock_sort_keeps_record_fifty_one_selected => Enter(Stock(Main, Command(Control::Sort))), [Selected(Stock(Main, Record(51)), true)],
                _ => Focus(Stock(Main, Record(51))), [FocusAccepted(true)],
                down_in_reverse_order_returns_to_record_fifty => Press(Key::Down), [Selected(Stock(Main, Record(50)), true)],
            }

            SIZES_AND_CAPACITY(Detail, []) {
                _ => Enter(Stock(Main, Record(1))), [],
                _ => Enter(Stock(Main, Open(Menu::Size))), [],
                extra_small_stock_rows_keep_the_selected_record => Enter(Stock(Main, Size(RowSize::ExtraSmall))), [Selected(Stock(Main, Record(1)), true)],
                _ => Enter(Stock(Main, Open(Menu::Size))), [],
                small_stock_rows_keep_the_selected_record => Enter(Stock(Main, Size(RowSize::Small))), [Selected(Stock(Main, Record(1)), true)],
                _ => Enter(Stock(Main, Open(Menu::Size))), [],
                medium_stock_rows_keep_the_selected_record => Enter(Stock(Main, Size(RowSize::Medium))), [Selected(Stock(Main, Record(1)), true)],
                _ => Enter(Stock(Main, Open(Menu::Size))), [],
                large_stock_rows_keep_the_selected_record => Enter(Stock(Main, Size(RowSize::Large))), [Selected(Stock(Main, Record(1)), true)],
                _ => Enter(Stock(Main, Open(Menu::Size))), [],
                custom_stock_rows_keep_the_selected_record => Enter(Stock(Main, Size(RowSize::FortyEight))), [Selected(Stock(Main, Record(1)), true)],
                _ => Enter(Stock(Main, Open(Menu::Header))), [],
                _ => Enter(Stock(Main, Header(HeaderHeight::Forty))), [],
                _ => Enter(Stock(Main, Open(Menu::Header))), [],
                _ => Enter(Stock(Main, Header(HeaderHeight::FortyEight))), [],
                _ => Enter(Stock(Main, Open(Menu::Header))), [],
                _ => Enter(Stock(Main, Header(HeaderHeight::Default))), [],
                _ => Enter(Stock(Main, Open(Menu::Rows))), [],
                one_hundred_stock_rows_keep_selection_and_virtualize_record_twenty => Enter(Stock(Main, RowCount(100))), [Text(StockTotal, "100 rows · 45 columns"), Selected(Stock(Main, Record(1)), true), Visible(Stock(Main, Record(20)), false)],
                _ => Enter(Stock(Main, Open(Menu::Rows))), [],
                five_hundred_stock_rows_keep_selection_and_virtualize_record_twenty => Enter(Stock(Main, RowCount(500))), [Text(StockTotal, "500 rows · 45 columns"), Selected(Stock(Main, Record(1)), true), Visible(Stock(Main, Record(20)), false)],
                _ => Enter(Stock(Main, Open(Menu::Rows))), [],
                five_thousand_stock_rows_keep_selection_and_virtualize_record_twenty => Enter(Stock(Main, RowCount(5000))), [Text(StockTotal, "5,000 rows · 45 columns"), Selected(Stock(Main, Record(1)), true), Visible(Stock(Main, Record(20)), false)],
                _ => Enter(Stock(Main, Open(Menu::Rows))), [],
                ten_thousand_stock_rows_keep_selection_and_virtualize_record_twenty => Enter(Stock(Main, RowCount(10000))), [Text(StockTotal, "10,000 rows · 45 columns"), Selected(Stock(Main, Record(1)), true), Visible(Stock(Main, Record(20)), false)],
                _ => Enter(Stock(Main, Open(Menu::Rows))), [],
                one_million_stock_rows_keep_selection_and_virtualize_record_twenty => Enter(Stock(Main, RowCount(1000000))), [Text(StockTotal, "1,000,000 rows · 45 columns"), Selected(Stock(Main, Record(1)), true), Visible(Stock(Main, Record(20)), false)],
                _ => Enter(Stock(Main, Open(Menu::Extra))), [],
                four_extra_columns_keep_one_million_rows_and_selection => Enter(Stock(Main, ExtraColumns(4))), [Text(StockTotal, "1,000,000 rows · 49 columns"), Selected(Stock(Main, Record(1)), true)],
                _ => Enter(Stock(Main, Open(Menu::Extra))), [],
                eight_extra_columns_keep_one_million_rows_and_selection => Enter(Stock(Main, ExtraColumns(8))), [Text(StockTotal, "1,000,000 rows · 53 columns"), Selected(Stock(Main, Record(1)), true)],
                _ => Enter(Stock(Main, Open(Menu::Extra))), [],
                sixteen_extra_columns_keep_one_million_rows_and_selection => Enter(Stock(Main, ExtraColumns(16))), [Text(StockTotal, "1,000,000 rows · 61 columns"), Selected(Stock(Main, Record(1)), true)],
                _ => Enter(Stock(Main, Open(Menu::Extra))), [],
                thirty_two_extra_columns_keep_one_million_rows_and_selection => Enter(Stock(Main, ExtraColumns(32))), [Text(StockTotal, "1,000,000 rows · 77 columns"), Selected(Stock(Main, Record(1)), true)],
                _ => Enter(Stock(Main, Open(Menu::Extra))), [],
                removing_extra_columns_keeps_one_million_rows_and_selection => Enter(Stock(Main, ExtraColumns(0))), [Text(StockTotal, "1,000,000 rows · 45 columns"), Selected(Stock(Main, Record(1)), true)],
            }

            INDEPENDENT_VIEWPORTS(Detail, []) {
                _ => Enter(File(Main, Notes)), [],
                _ => Enter(FileSort), [],
                scrolling_stocks_shows_record_eleven => ScrollStockToRecord(11), [Visible(Stock(Main, Record(11)), true)],
                scrolling_files_loads_a_batch_without_hiding_stock_record_eleven => ScrollFiles(FileScroll::NearEnd), [Text(FileBatches, "Two batches loaded"), Visible(Stock(Main, Record(11)), true)],
                scrolling_back_to_the_first_files_keeps_notes_selected => ScrollFiles(FileScroll::Start), [Selected(File(Main, Notes), true), Text(SelectedFile, "Selected: Notes")],
            }

            PREVIEW_EXPORT_WITHOUT_DESTINATION(PreviewWithoutDestination, []) {
                _ => Enter(Stock(Preview, Open(Menu::Rows))), [],
                _ => Enter(Stock(Preview, RowCount(100))), [],
                _ => Enter(Stock(Preview, Command(Control::Sort))), [],
                preview_export_reports_a_missing_destination_and_writes_nothing => Enter(Stock(Preview, Command(Control::Export))), [ErrorContains("export directory"), EmptyExport],
            }

            PREVIEW_EXPORT(PreviewWithDestination, []) {
                _ => Enter(Stock(Preview, Open(Menu::Rows))), [],
                _ => Enter(Stock(Preview, RowCount(100))), [],
                _ => Enter(Stock(Preview, Command(Control::Sort))), [],
                preview_export_writes_the_sorted_rows_and_default_column_order => Enter(Stock(Preview, Command(Control::Export))), [ExportMatches(Csv {
                    record_count: 100,
                    header_start: "ID,Market,Name,Symbol,",
                    header_end: None,
                    first_record_start: "100,SG,River,RVR.SG,",
                    last_record_start: "1,US,\"Oak, Inc.\",OAK.US,",
                })],
                opening_detail_keeps_the_exported_stock_count_and_order => Enter(Detail), [Text(StockTotal, "100 rows · 45 columns"), Visible(Stock(Main, Record(100)), true)],
            }
        }
    };
}

pub(super) use datatable_examples;
