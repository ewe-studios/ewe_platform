use super::{
    dsl::{FileTree, Observation::*},
    protocol::{
        Input::{self, Activate, Click, DragAwayFromFolder, Focus, Key as Press, RightClick, Type},
        Item::*,
        Key::*,
        TreePanel,
    },
};

const DETAIL: &[Input] = &[Activate(TreeCard)];
const OPEN_FOLDER: &[Input] = &[Activate(TreeCard), Activate(ToggleDocuments)];
const POINTER_FILE: &[Input] = &[Activate(TreeCard), Click(Disclosure), Click(File)];
const FOLDER_MENU: &[Input] = &[
    Activate(TreeCard),
    Activate(ToggleDocuments),
    Activate(File),
    Focus(Folder),
    Press(ContextMenu),
];
const PREVIEW: &[Input] = &[Activate(Components), Type(ComponentSearch, "tree")];
const CLOSED_PREVIEW: &[Input] = &[
    Activate(Components),
    Type(ComponentSearch, "tree"),
    Focus(Folder),
    Press(Right),
    Focus(Folder),
    Press(Down),
    Press(Enter),
    Activate(Actions),
    Activate(Copy),
    Activate(CloseMenu),
];
const RETURNED_DETAIL: &[Input] = &[
    Activate(Components),
    Type(ComponentSearch, "tree"),
    Focus(Folder),
    Press(Right),
    Focus(Folder),
    Press(Down),
    Press(Enter),
    Activate(Actions),
    Activate(Copy),
    Activate(CloseMenu),
    Focus(File),
    Press(Left),
    Press(Left),
    Activate(TreeCard),
    Activate(ToggleDocuments),
];
const KEYBOARD_COPY_PATH: &[Input] = &[
    Activate(TreeCard),
    Activate(ToggleDocuments),
    Activate(File),
    Focus(File),
    Press(ContextMenu),
    Press(Down),
    Press(Down),
    Press(Right),
    Press(Down),
];
const COUNTED_MENU_COMMANDS: &[&[Input]] = &[
    &[Activate(Actions), Click(Open)],
    &[Activate(Actions), Activate(Rename)],
    &[Activate(Actions), Activate(Copy), Click(CopyName)],
    &[Activate(Actions), Activate(Copy), Activate(CopyPath)],
    &[Activate(Actions), Click(Delete)],
];
const BACK_MENU: &[Input] = &[
    Activate(Components),
    Type(ComponentSearch, "tree"),
    Activate(TreeCard),
    Activate(ToggleDocuments),
    Activate(File),
    Activate(Actions),
    Activate(Copy),
];

pub(super) struct TreeSpec<'a, D> {
    tree: FileTree<'a, D>,
}

impl<'a, D: TreePanel> TreeSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            tree: FileTree::new(panel),
        }
    }

    pub(super) async fn detail_starts_with_the_file_hidden(&mut self) {
        self.tree.when(Activate(TreeCard)).await;
        self.tree.then(&[Visible(File, false)]).await;
    }

    pub(super) async fn disclosure_reveals_the_child(&mut self) {
        self.tree.given(DETAIL).await;
        self.tree.when(Click(Disclosure)).await;
        self.tree.then(&[Visible(File, true)]).await;
    }

    pub(super) async fn pointer_selects_the_file_and_displays_its_path(&mut self) {
        self.tree.given(DETAIL).await;
        self.tree.given(&[Click(Disclosure)]).await;
        self.tree.when(Click(File)).await;
        self.tree
            .then(&[
                Selected(File, true),
                Text(Path, "Documents/Project brief.pdf"),
            ])
            .await;
    }

    pub(super) async fn shortcut_opens_the_file_menu_with_copy_closed(&mut self) {
        self.tree.given(POINTER_FILE).await;
        self.tree.given(&[Focus(File)]).await;
        self.tree.when(Press(ContextMenu)).await;
        self.tree
            .then(&[
                Text(MenuTitle, "Actions for Project brief.pdf"),
                Visible(CopyName, false),
            ])
            .await;
    }

    pub(super) async fn copy_opens_both_file_choices(&mut self) {
        self.tree.given(POINTER_FILE).await;
        self.tree.given(&[Focus(File), Press(ContextMenu)]).await;
        self.tree.when(Activate(Copy)).await;
        self.tree
            .then(&[Visible(CopyName, true), Visible(CopyPath, true)])
            .await;
    }

    pub(super) async fn file_menu_open_reports_the_file_and_closes(&mut self) {
        self.tree.given(POINTER_FILE).await;
        self.given_an_open_file_menu().await;
        self.tree.when(Click(Open)).await;
        self.tree
            .then(&[
                Text(Result, "Open: Project brief.pdf"),
                Visible(MenuTitle, false),
                Visible(CopyPath, false),
            ])
            .await;
    }

    pub(super) async fn file_menu_rename_reports_the_file_and_closes(&mut self) {
        self.given_the_file_menu_after(&[Click(Open)]).await;
        self.tree.when(Activate(Rename)).await;
        self.tree
            .then(&[
                Text(Result, "Rename: Project brief.pdf"),
                Visible(MenuTitle, false),
                Visible(CopyPath, false),
            ])
            .await;
    }

    pub(super) async fn file_menu_copy_name_reports_the_file_and_closes(&mut self) {
        self.given_the_file_menu_after(&[Click(Open), Activate(Rename)])
            .await;
        self.tree.given(&[Activate(Copy)]).await;
        self.tree.when(Activate(CopyName)).await;
        self.tree
            .then(&[
                Text(Result, "Copy Name: Project brief.pdf"),
                Visible(MenuTitle, false),
                Visible(CopyPath, false),
            ])
            .await;
    }

    pub(super) async fn file_menu_copy_path_reports_the_file_and_closes(&mut self) {
        self.given_the_file_menu_after(&[Click(Open), Activate(Rename), Activate(CopyName)])
            .await;
        self.tree.given(&[Activate(Copy)]).await;
        self.tree.when(Activate(CopyPath)).await;
        self.tree
            .then(&[
                Text(Result, "Copy Path: Documents/Project brief.pdf"),
                Visible(MenuTitle, false),
                Visible(CopyPath, false),
            ])
            .await;
    }

    pub(super) async fn file_menu_delete_reports_the_file_and_closes(&mut self) {
        self.given_the_file_menu_after(&[
            Click(Open),
            Activate(Rename),
            Activate(CopyName),
            Activate(CopyPath),
        ])
        .await;
        self.tree.when(Activate(Delete)).await;
        self.tree
            .then(&[
                Text(Result, "Delete: Project brief.pdf"),
                Visible(MenuTitle, false),
                Visible(CopyPath, false),
            ])
            .await;
    }

    pub(super) async fn reset_clears_the_selection_and_the_last_command(&mut self) {
        self.given_file_commands(&[
            Click(Open),
            Activate(Rename),
            Activate(CopyName),
            Activate(CopyPath),
            Activate(Delete),
        ])
        .await;
        self.tree.when(Activate(Reset)).await;
        self.tree
            .then(&[
                Visible(Result, false),
                Visible(Path, false),
                Text(Current, "No selected file"),
            ])
            .await;
    }

    pub(super) async fn preview_right_expands_the_folder(&mut self) {
        self.tree.given(PREVIEW).await;
        self.tree.given(&[Focus(Folder)]).await;
        self.tree.when(Press(Right)).await;
        self.tree.then(&[Expanded(Folder, true)]).await;
    }

    pub(super) async fn preview_down_moves_focus_to_the_child(&mut self) {
        self.tree.given(PREVIEW).await;
        self.tree
            .given(&[Focus(Folder), Press(Right), Focus(Folder)])
            .await;
        self.tree.when(Press(Down)).await;
        self.tree.then(&[Focused(File)]).await;
    }

    pub(super) async fn preview_enter_selects_the_focused_file(&mut self) {
        self.tree.given(PREVIEW).await;
        self.tree
            .given(&[Focus(Folder), Press(Right), Focus(Folder), Press(Down)])
            .await;
        self.tree.when(Press(Enter)).await;
        self.tree.then(&[Selected(File, true)]).await;
    }

    pub(super) async fn preview_close_discards_the_open_copy_menu(&mut self) {
        self.tree.given(PREVIEW).await;
        self.tree
            .given(&[
                Focus(Folder),
                Press(Right),
                Focus(Folder),
                Press(Down),
                Press(Enter),
                Activate(Actions),
                Activate(Copy),
            ])
            .await;
        self.tree.when(Activate(CloseMenu)).await;
        self.tree
            .then(&[Visible(Result, false), Visible(CopyName, false)])
            .await;
    }

    pub(super) async fn preview_left_moves_focus_to_the_parent(&mut self) {
        self.tree.given(CLOSED_PREVIEW).await;
        self.tree.given(&[Focus(File)]).await;
        self.tree.when(Press(Left)).await;
        self.tree.then(&[Focused(Folder)]).await;
    }

    pub(super) async fn preview_left_collapses_the_focused_parent(&mut self) {
        self.tree.given(CLOSED_PREVIEW).await;
        self.tree.given(&[Focus(File), Press(Left)]).await;
        self.tree.when(Press(Left)).await;
        self.tree
            .then(&[
                Expanded(Folder, false),
                Visible(File, false),
                Visible(Actions, false),
            ])
            .await;
    }

    pub(super) async fn reopening_documents_in_detail_restores_the_preview_selection(&mut self) {
        self.tree.given(CLOSED_PREVIEW).await;
        self.tree
            .given(&[Focus(File), Press(Left), Press(Left), Activate(TreeCard)])
            .await;
        self.tree.when(Activate(ToggleDocuments)).await;
        self.tree.then(&[Selected(File, true)]).await;
    }

    pub(super) async fn detail_actions_after_preview_start_with_copy_closed(&mut self) {
        self.tree.given(RETURNED_DETAIL).await;
        self.tree.when(Activate(Actions)).await;
        self.tree.then(&[Visible(CopyName, false)]).await;
    }

    pub(super) async fn detail_rename_uses_the_retained_preview_selection(&mut self) {
        self.tree.given(RETURNED_DETAIL).await;
        self.tree.given(&[Activate(Actions)]).await;
        self.tree.when(Activate(Rename)).await;
        self.tree
            .then(&[Text(Result, "Rename: Project brief.pdf")])
            .await;
    }

    pub(super) async fn focusing_the_folder_preserves_the_file_selection(&mut self) {
        self.tree.given(OPEN_FOLDER).await;
        self.tree.given(&[Activate(File)]).await;
        self.tree.when(Focus(Folder)).await;
        self.tree.then(&[Selected(File, true)]).await;
    }

    pub(super) async fn shortcut_targets_the_focused_folder(&mut self) {
        self.tree.given(OPEN_FOLDER).await;
        self.tree.given(&[Activate(File), Focus(Folder)]).await;
        self.tree.when(Press(ContextMenu)).await;
        self.tree
            .then(&[Text(MenuTitle, "Actions for Documents")])
            .await;
    }

    pub(super) async fn escaping_the_folder_menu_returns_focus_to_the_folder(&mut self) {
        self.tree.given(FOLDER_MENU).await;
        self.tree.given(&[Focus(Rename)]).await;
        self.tree.when(Press(Escape)).await;
        self.tree
            .then(&[
                Visible(MenuTitle, false),
                Focused(Folder),
                Visible(Result, false),
            ])
            .await;
    }

    pub(super) async fn rename_after_reopening_the_folder_menu_uses_the_folder(&mut self) {
        self.tree.given(FOLDER_MENU).await;
        self.tree
            .given(&[Focus(Rename), Press(Escape), Press(ContextMenu)])
            .await;
        self.tree.when(Activate(Rename)).await;
        self.tree.then(&[Text(Result, "Rename: Documents")]).await;
    }

    pub(super) async fn space_selects_the_folder_before_secondary_click(&mut self) {
        self.tree.given(OPEN_FOLDER).await;
        self.tree.given(&[Focus(Folder)]).await;
        self.tree.when(Press(Space)).await;
        self.tree.then(&[Selected(Folder, true)]).await;
    }

    pub(super) async fn secondary_click_on_file_preserves_selection(&mut self) {
        self.tree.given(OPEN_FOLDER).await;
        self.tree.given(&[Focus(Folder), Press(Space)]).await;
        self.tree.when(RightClick(File)).await;
        self.tree
            .then(&[
                Selected(Folder, true),
                Selected(File, false),
                Visible(Open, true),
            ])
            .await;
    }

    pub(super) async fn copy_path_from_secondary_click_on_file_uses_that_row(&mut self) {
        self.tree.given(OPEN_FOLDER).await;
        self.tree
            .given(&[Focus(Folder), Press(Space), RightClick(File), Click(Copy)])
            .await;
        self.tree.when(Click(CopyPath)).await;
        self.tree
            .then(&[
                Text(Result, "Copy Path: Documents/Project brief.pdf"),
                Visible(MenuTitle, false),
                Selected(Folder, true),
                Selected(File, false),
                Focused(File),
            ])
            .await;
    }

    pub(super) async fn space_selects_the_file_before_secondary_click(&mut self) {
        self.tree.given(OPEN_FOLDER).await;
        self.tree
            .given(&[
                Focus(Folder),
                Press(Space),
                RightClick(File),
                Click(Copy),
                Click(CopyPath),
            ])
            .await;
        self.tree.given(&[Focus(File)]).await;
        self.tree.when(Press(Space)).await;
        self.tree.then(&[Selected(File, true)]).await;
    }

    pub(super) async fn secondary_click_on_folder_preserves_selection(&mut self) {
        self.tree.given(OPEN_FOLDER).await;
        self.tree
            .given(&[
                Focus(Folder),
                Press(Space),
                RightClick(File),
                Click(Copy),
                Click(CopyPath),
            ])
            .await;
        self.tree.given(&[Focus(File), Press(Space)]).await;
        self.tree.when(RightClick(Folder)).await;
        self.tree
            .then(&[
                Selected(File, true),
                Selected(Folder, false),
                Visible(Open, false),
            ])
            .await;
    }

    pub(super) async fn copy_path_from_secondary_click_on_folder_uses_that_row(&mut self) {
        self.tree.given(OPEN_FOLDER).await;
        self.tree
            .given(&[
                Focus(Folder),
                Press(Space),
                RightClick(File),
                Click(Copy),
                Click(CopyPath),
            ])
            .await;
        self.tree
            .given(&[Focus(File), Press(Space), RightClick(Folder), Click(Copy)])
            .await;
        self.tree.when(Click(CopyPath)).await;
        self.tree
            .then(&[
                Text(Result, "Copy Path: Documents"),
                Visible(MenuTitle, false),
                Selected(File, true),
                Selected(Folder, false),
                Focused(Folder),
            ])
            .await;
    }

    pub(super) async fn folder_menu_offers_rename_without_open(&mut self) {
        self.tree.given(DETAIL).await;
        self.tree.given(&[Focus(Folder)]).await;
        self.tree.when(Press(ContextMenu)).await;
        self.tree
            .then(&[Visible(Rename, true), Visible(Open, false)])
            .await;
    }

    pub(super) async fn folder_delete_reports_the_folder_without_selecting_it(&mut self) {
        self.tree.given(DETAIL).await;
        self.tree.given(&[Focus(Folder), Press(ContextMenu)]).await;
        self.tree.when(Activate(Delete)).await;
        self.tree
            .then(&[Text(Result, "Delete: Documents"), Selected(Folder, false)])
            .await;
    }

    pub(super) async fn dragging_away_cancels_folder_activation(&mut self) {
        self.tree.given(DETAIL).await;
        self.tree.when(DragAwayFromFolder).await;
        self.tree
            .then(&[Expanded(Folder, false), Selected(Folder, false)])
            .await;
    }

    pub(super) async fn folder_click_expands_and_selects_the_first_row(&mut self) {
        self.tree.given(DETAIL).await;
        self.tree.given(&[DragAwayFromFolder]).await;
        self.tree.when(Click(Folder)).await;
        self.tree
            .then(&[
                Expanded(Folder, true),
                Selected(Folder, true),
                Text(Index, "Selected Index: 0"),
            ])
            .await;
    }

    pub(super) async fn space_selects_the_second_row_without_renaming_it(&mut self) {
        self.tree.given(DETAIL).await;
        self.tree
            .given(&[DragAwayFromFolder, Click(Folder), Focus(File)])
            .await;
        self.tree.when(Press(Space)).await;
        self.tree
            .then(&[Text(Index, "Selected Index: 1"), Visible(Result, false)])
            .await;
    }

    pub(super) async fn enter_after_space_requests_file_rename(&mut self) {
        self.tree.given(DETAIL).await;
        self.tree
            .given(&[
                DragAwayFromFolder,
                Click(Folder),
                Focus(File),
                Press(Space),
                Focus(File),
            ])
            .await;
        self.tree.when(Press(Enter)).await;
        self.tree
            .then(&[Text(Result, "Rename: Project brief.pdf")])
            .await;
    }

    pub(super) async fn second_folder_click_collapses_and_selects_the_folder(&mut self) {
        self.tree.given(DETAIL).await;
        self.tree
            .given(&[
                DragAwayFromFolder,
                Click(Folder),
                Focus(File),
                Press(Space),
                Focus(File),
                Press(Enter),
            ])
            .await;
        self.tree.when(Click(Folder)).await;
        self.tree
            .then(&[
                Expanded(Folder, false),
                Visible(File, false),
                Text(Path, "Documents"),
            ])
            .await;
    }

    pub(super) async fn enter_requests_folder_rename_without_expanding_it(&mut self) {
        self.tree.given(DETAIL).await;
        self.tree
            .given(&[
                DragAwayFromFolder,
                Click(Folder),
                Focus(File),
                Press(Space),
                Focus(File),
                Press(Enter),
                Click(Folder),
                Focus(Folder),
            ])
            .await;
        self.tree.when(Press(Enter)).await;
        self.tree
            .then(&[Text(Result, "Rename: Documents"), Expanded(Folder, false)])
            .await;
    }

    pub(super) async fn instructions_name_enter_and_secondary_click(&mut self) {
        self.tree.when(Activate(TreeCard)).await;
        self.tree
            .then_the_instructions_describe_enter_and_right_click()
            .await;
    }

    pub(super) async fn selecting_the_file_after_keyboard_expansion_displays_its_path(&mut self) {
        self.tree.given(DETAIL).await;
        self.tree
            .given(&[Focus(Reset), Focus(Folder), Press(Right)])
            .await;
        self.tree.when(Activate(File)).await;
        self.tree
            .then(&[Text(Path, "Documents/Project brief.pdf")])
            .await;
    }

    pub(super) async fn filter_without_matches_hides_the_document_root(&mut self) {
        self.tree.given(DETAIL).await;
        self.tree.when(Type(RootFilter, "missing")).await;
        self.tree.then(&[Visible(Folder, false)]).await;
    }

    pub(super) async fn select_item_with_no_roots_keeps_selection_and_result_empty(&mut self) {
        self.tree.given(DETAIL).await;
        self.tree.given(&[Type(RootFilter, "missing")]).await;
        self.tree.when(Activate(SelectItem)).await;
        self.tree
            .then(&[
                Text(Current, "No selected file"),
                Visible(Index, false),
                Visible(Result, false),
            ])
            .await;
    }

    pub(super) async fn select_item_matches_the_path_to_a_selected_root(&mut self) {
        self.tree.given(DETAIL).await;
        self.tree.when(Activate(SelectItem)).await;
        self.tree.then_the_path_matches_a_selected_root().await;
    }

    pub(super) async fn shortcut_focuses_open_for_a_file(&mut self) {
        self.tree.given(OPEN_FOLDER).await;
        self.tree.given(&[Activate(File), Focus(File)]).await;
        self.tree.when(Press(ContextMenu)).await;
        self.tree.then(&[Focused(Open)]).await;
    }

    pub(super) async fn down_moves_from_open_to_rename(&mut self) {
        self.tree.given(OPEN_FOLDER).await;
        self.tree
            .given(&[Activate(File), Focus(File), Press(ContextMenu)])
            .await;
        self.tree.when(Press(Down)).await;
        self.tree.then(&[Focused(Rename)]).await;
    }

    pub(super) async fn down_moves_from_rename_to_copy(&mut self) {
        self.tree.given(OPEN_FOLDER).await;
        self.tree
            .given(&[Activate(File), Focus(File), Press(ContextMenu), Press(Down)])
            .await;
        self.tree.when(Press(Down)).await;
        self.tree.then(&[Focused(Copy)]).await;
    }

    pub(super) async fn right_opens_copy_and_focuses_name(&mut self) {
        self.tree.given(OPEN_FOLDER).await;
        self.tree
            .given(&[
                Activate(File),
                Focus(File),
                Press(ContextMenu),
                Press(Down),
                Press(Down),
            ])
            .await;
        self.tree.when(Press(Right)).await;
        self.tree.then(&[Focused(CopyName)]).await;
    }

    pub(super) async fn down_moves_from_name_to_path(&mut self) {
        self.tree.given(OPEN_FOLDER).await;
        self.tree
            .given(&[
                Activate(File),
                Focus(File),
                Press(ContextMenu),
                Press(Down),
                Press(Down),
                Press(Right),
            ])
            .await;
        self.tree.when(Press(Down)).await;
        self.tree.then(&[Focused(CopyPath)]).await;
    }

    pub(super) async fn escape_from_path_closes_only_copy_and_focuses_its_trigger(&mut self) {
        self.tree.given(KEYBOARD_COPY_PATH).await;
        self.tree.when(Press(Escape)).await;
        self.tree
            .then(&[
                Focused(Copy),
                Visible(CopyName, false),
                Visible(Rename, true),
            ])
            .await;
    }

    pub(super) async fn escape_from_copy_closes_the_parent_menu_without_a_command(&mut self) {
        self.tree.given(KEYBOARD_COPY_PATH).await;
        self.tree.given(&[Press(Escape)]).await;
        self.tree.when(Press(Escape)).await;
        self.tree
            .then(&[
                Visible(Result, false),
                Focused(File),
                Visible(MenuTitle, false),
            ])
            .await;
    }

    pub(super) async fn keyboard_path_after_cancel_and_reopen_reports_the_path_and_returns_focus(
        &mut self,
    ) {
        self.tree.given(KEYBOARD_COPY_PATH).await;
        self.tree
            .given(&[
                Press(Escape),
                Press(Escape),
                Press(ContextMenu),
                Press(Down),
                Press(Down),
                Press(Right),
                Press(Down),
            ])
            .await;
        self.tree.when(Press(Enter)).await;
        self.tree
            .then(&[
                Text(Result, "Copy Path: Documents/Project brief.pdf"),
                Focused(File),
                Visible(MenuTitle, false),
            ])
            .await;
    }

    pub(super) async fn the_tree_starts_with_no_commands(&mut self) {
        self.tree.when(Activate(TreeCard)).await;
        self.tree.then(&[CommandCount(0)]).await;
    }

    pub(super) async fn closing_a_menu_does_not_add_a_command(&mut self) {
        self.tree.given(OPEN_FOLDER).await;
        self.tree
            .given(&[Click(File), Focus(File), Press(ContextMenu)])
            .await;
        self.tree.when(Activate(CloseMenu)).await;
        self.tree.then(&[CommandCount(0)]).await;
    }

    pub(super) async fn accepting_open_adds_one_command(&mut self) {
        self.given_the_next_counted_menu_command(0).await;
        self.tree.when(Click(Open)).await;
        self.tree
            .then(&[CommandCount(1), Visible(MenuTitle, false)])
            .await;
    }

    pub(super) async fn accepting_rename_adds_one_command(&mut self) {
        self.given_the_next_counted_menu_command(1).await;
        self.tree.when(Activate(Rename)).await;
        self.tree
            .then(&[CommandCount(2), Visible(MenuTitle, false)])
            .await;
    }

    pub(super) async fn accepting_copy_name_adds_one_command(&mut self) {
        self.given_the_next_counted_menu_command(2).await;
        self.tree.when(Click(CopyName)).await;
        self.tree
            .then(&[CommandCount(3), Visible(MenuTitle, false)])
            .await;
    }

    pub(super) async fn accepting_copy_path_adds_one_command(&mut self) {
        self.given_the_next_counted_menu_command(3).await;
        self.tree.when(Activate(CopyPath)).await;
        self.tree
            .then(&[CommandCount(4), Visible(MenuTitle, false)])
            .await;
    }

    pub(super) async fn accepting_delete_adds_one_command(&mut self) {
        self.given_the_next_counted_menu_command(4).await;
        self.tree.when(Click(Delete)).await;
        self.tree
            .then(&[CommandCount(5), Visible(MenuTitle, false)])
            .await;
    }

    pub(super) async fn enter_on_the_selected_file_adds_one_command(&mut self) {
        self.given_counted_menu_commands(5).await;
        self.tree.given(&[Focus(File)]).await;
        self.tree.given_the_command_count(5).await;
        self.tree.when(Press(Enter)).await;
        self.tree.then(&[CommandCount(6)]).await;
    }

    pub(super) async fn reset_clears_the_command_count(&mut self) {
        self.given_counted_menu_commands(5).await;
        self.tree.given(&[Focus(File), Press(Enter)]).await;
        self.tree.when(Activate(Reset)).await;
        self.tree.then(&[CommandCount(0)]).await;
    }

    pub(super) async fn copy_path_is_visible_before_leaving_detail(&mut self) {
        self.tree.given(PREVIEW).await;
        self.tree
            .given(&[
                Activate(TreeCard),
                Activate(ToggleDocuments),
                Activate(File),
                Activate(Actions),
            ])
            .await;
        self.tree.when(Activate(Copy)).await;
        self.tree.then(&[Visible(CopyPath, true)]).await;
    }

    pub(super) async fn back_restores_gallery_filter_focus_and_selection_and_closes_menus(
        &mut self,
    ) {
        self.tree.given(BACK_MENU).await;
        self.tree.when(Activate(Back)).await;
        self.tree
            .then(&[
                Value(ComponentSearch, "tree"),
                Focused(TreeCard),
                Selected(File, true),
                Visible(MenuTitle, false),
                Visible(CopyPath, false),
            ])
            .await;
    }

    pub(super) async fn reopening_detail_after_back_keeps_selection_without_transient_state(
        &mut self,
    ) {
        self.tree.given(BACK_MENU).await;
        self.tree.given(&[Activate(Back)]).await;
        self.tree.when(Activate(TreeCard)).await;
        self.tree
            .then(&[
                Selected(File, true),
                Visible(MenuTitle, false),
                Visible(Result, false),
            ])
            .await;
    }

    async fn given_file_commands(&mut self, commands: &[Input]) {
        self.tree.given(POINTER_FILE).await;
        for &command in commands {
            self.given_an_open_file_menu().await;
            if matches!(command, Activate(CopyName | CopyPath)) {
                self.tree.given(&[Activate(Copy)]).await;
            }
            self.tree.given(&[command]).await;
        }
    }

    async fn given_the_file_menu_after(&mut self, commands: &[Input]) {
        self.given_file_commands(commands).await;
        self.given_an_open_file_menu().await;
    }

    async fn given_an_open_file_menu(&mut self) {
        self.tree.given(&[Focus(File), Press(ContextMenu)]).await;
        self.tree
            .given_observations(&[
                Text(MenuTitle, "Actions for Project brief.pdf"),
                Visible(CopyName, false),
            ])
            .await;
    }

    async fn given_counted_menu_commands(&mut self, count: usize) {
        self.tree.given(OPEN_FOLDER).await;
        self.tree
            .given(&[
                Click(File),
                Focus(File),
                Press(ContextMenu),
                Activate(CloseMenu),
            ])
            .await;
        for steps in &COUNTED_MENU_COMMANDS[..count] {
            self.tree.given(steps).await;
        }
    }

    async fn given_the_next_counted_menu_command(&mut self, previous_count: usize) {
        self.given_counted_menu_commands(previous_count).await;
        let steps = COUNTED_MENU_COMMANDS[previous_count];
        let (_, menu_setup) = steps.split_last().expect("The next menu choice");
        self.tree.given(menu_setup).await;
        self.tree.given_the_command_count(previous_count).await;
    }
}
