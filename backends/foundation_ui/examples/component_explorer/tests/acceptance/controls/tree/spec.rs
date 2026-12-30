use super::{
    dsl::{FileTree, Observation::*},
    protocol::{
        IconKind::*,
        Input::{
            self, Activate, Click, DragAwayFromSrc, Focus, Key as Press, RightClick, SeedClipboard,
            Type,
        },
        Item::*,
        Key::*,
        TreePanel,
    },
};

const DETAIL: &[Input] = &[Activate(TreeCard)];
const SRC_OPEN: &[Input] = &[Activate(TreeCard), Click(Src)];
const TREE_RS_SELECTED: &[Input] = &[Activate(TreeCard), Click(Src), Click(TreeRs)];
const TREE_RS_MENU: &[Input] = &[
    Activate(TreeCard),
    Click(Src),
    Click(TreeRs),
    RightClick(TreeRs),
];
const KEYBOARD_COPY_PATH: &[Input] = &[
    Activate(TreeCard),
    Click(Src),
    Click(TreeRs),
    Focus(TreeRs),
    Press(ContextMenu),
    Press(Down),
    Press(Down),
    Press(Right),
    Press(Down),
];
const PREVIEW: &[Input] = &[Activate(Components), Type(ComponentSearch, "tree")];

pub(super) struct TreeSpec<'a, D> {
    tree: FileTree<'a, D>,
}

impl<'a, D: TreePanel> TreeSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            tree: FileTree::new(panel),
        }
    }

    pub(super) async fn open_tree(&mut self) {
        self.tree.when(Activate(TreeCard)).await;
        self.tree
            .then(&[
                Text(Title, "File tree"),
                Above(SelectRoot, Title),
                Above(Title, TreeFrame),
                Visible(GpuiComponent, true),
                Visible(Crates, true),
                Visible(Ui, true),
                Visible(Src, true),
                Visible(CargoToml, true),
                Visible(Story, true),
                Visible(ReadmeMd, true),
                Visible(TreeRs, false),
                Visible(ModRs, false),
                Visible(TreeStoryRs, false),
                Visible(GalleryRs, false),
                Icon(GpuiComponent, FolderOpen),
                Icon(Crates, FolderOpen),
                Icon(Ui, FolderOpen),
                Icon(Src, Folder),
                Icon(Story, Folder),
                Icon(CargoToml, File),
                Icon(ReadmeMd, File),
                Visible(Index, false),
                Visible(Path, false),
                Visible(Result, false),
                CommandCount(0),
            ])
            .await;
        self.tree
            .then_the_instructions_describe_enter_and_right_click()
            .await;
    }

    pub(super) async fn expand_crates(&mut self) {
        self.tree.given(DETAIL).await;
        self.tree.given(&[Click(Crates)]).await;
        self.tree
            .given_observations(&[
                Visible(Ui, false),
                Visible(Story, false),
                Visible(ReadmeMd, true),
                Icon(Crates, Folder),
            ])
            .await;
        self.tree.when(Click(Crates)).await;
        self.tree
            .then(&[
                Visible(Ui, true),
                Visible(Story, true),
                Visible(ReadmeMd, true),
                IndentDelta(Ui, Crates, 16.0),
                IndentDelta(Story, Crates, 16.0),
                IndentDelta(ReadmeMd, GpuiComponent, 16.0),
                Icon(Crates, FolderOpen),
                Selected(Crates, true),
                Text(Index, "Selected Index: 1"),
                Text(Path, "Selected: gpui-component/crates"),
            ])
            .await;
    }

    pub(super) async fn expand_src(&mut self) {
        self.tree.given(DETAIL).await;
        self.tree.given(&[DragAwayFromSrc]).await;
        self.tree
            .given_observations(&[
                Expanded(Src, false),
                Selected(Src, false),
                Visible(TreeRs, false),
            ])
            .await;
        self.tree.when(Click(Src)).await;
        self.tree
            .then(&[
                Visible(TreeRs, true),
                Visible(ModRs, true),
                Above(TreeRs, ModRs),
                Above(ModRs, CargoToml),
                IndentDelta(TreeRs, Src, 16.0),
                IndentDelta(ModRs, Src, 16.0),
                IndentDelta(CargoToml, Ui, 16.0),
                Icon(Src, FolderOpen),
                Selected(Src, true),
                Text(Index, "Selected Index: 3"),
                Text(Path, "Selected: gpui-component/crates/component/src"),
            ])
            .await;
    }

    pub(super) async fn select_tree_rs(&mut self) {
        self.tree.given(SRC_OPEN).await;
        self.tree.when(Click(TreeRs)).await;
        self.tree
            .then(&[
                Selected(TreeRs, true),
                Selected(Src, false),
                Expanded(Src, true),
                Text(Index, "Selected Index: 4"),
                Text(
                    Path,
                    "Selected: gpui-component/crates/component/src/tree.rs",
                ),
            ])
            .await;
    }

    pub(super) async fn press_enter_renames_selected_file(&mut self) {
        self.tree.given(TREE_RS_SELECTED).await;
        self.tree.given(&[Focus(TreeRs)]).await;
        self.tree.when(Press(Enter)).await;
        self.tree
            .then(&[
                Log("Renaming: tree.rs (gpui-component/crates/component/src/tree.rs)"),
                CommandCount(1),
                Selected(TreeRs, true),
                Text(Index, "Selected Index: 4"),
                Text(
                    Path,
                    "Selected: gpui-component/crates/component/src/tree.rs",
                ),
            ])
            .await;
    }

    pub(super) async fn read_context_actions(&mut self) {
        self.tree.given(TREE_RS_SELECTED).await;
        self.tree.when(RightClick(TreeRs)).await;
        self.tree
            .then(&[
                Visible(Open, true),
                Visible(Rename, true),
                Text(RenameShortcut, "Enter"),
                Visible(Copy, true),
                Visible(CopyArrow, true),
                Visible(Divider, true),
                Visible(Delete, true),
                Above(Open, Rename),
                Above(Rename, Copy),
                Above(Copy, Divider),
                Above(Divider, Delete),
                Visible(CopyName, false),
                Visible(CopyPath, false),
                Selected(TreeRs, true),
                Text(Index, "Selected Index: 4"),
            ])
            .await;
    }

    pub(super) async fn open_copy_submenu(&mut self) {
        self.tree.given(TREE_RS_MENU).await;
        self.tree.given(&[SeedClipboard("Before")]).await;
        self.tree.when(Activate(Copy)).await;
        self.tree
            .then(&[
                Visible(Open, true),
                Visible(Rename, true),
                Visible(CopyName, true),
                Visible(CopyPath, true),
                Above(CopyName, CopyPath),
                Selected(TreeRs, true),
                Text(Index, "Selected Index: 4"),
                Clipboard("Before"),
                CommandCount(0),
            ])
            .await;
    }

    pub(super) async fn choose_copy_name(&mut self) {
        self.tree.given(TREE_RS_MENU).await;
        self.tree
            .given(&[SeedClipboard("Before"), Activate(Copy)])
            .await;
        self.tree
            .given_observations(&[
                Visible(CopyName, true),
                Visible(CopyPath, true),
                Above(CopyName, CopyPath),
                CommandCount(0),
            ])
            .await;
        self.tree.when(Click(CopyName)).await;
        self.tree
            .then(&[
                Visible(Open, false),
                Visible(CopyName, false),
                Visible(CopyPath, false),
                Clipboard("Before"),
                Selected(TreeRs, true),
                Text(Index, "Selected Index: 4"),
                Text(
                    Path,
                    "Selected: gpui-component/crates/component/src/tree.rs",
                ),
                Log("Copying name: tree.rs"),
                CommandCount(1),
            ])
            .await;
    }

    pub(super) async fn choose_copy_path(&mut self) {
        self.tree.given(TREE_RS_MENU).await;
        self.tree
            .given(&[SeedClipboard("Before"), Activate(Copy)])
            .await;
        self.tree
            .given_observations(&[
                Visible(CopyName, true),
                Visible(CopyPath, true),
                Above(CopyName, CopyPath),
                CommandCount(0),
            ])
            .await;
        self.tree.when(Click(CopyPath)).await;
        self.tree
            .then(&[
                Visible(Open, false),
                Visible(CopyName, false),
                Visible(CopyPath, false),
                Clipboard("Before"),
                Selected(TreeRs, true),
                Text(Index, "Selected Index: 4"),
                Text(
                    Path,
                    "Selected: gpui-component/crates/component/src/tree.rs",
                ),
                Log("Copying path: gpui-component/crates/component/src/tree.rs"),
                CommandCount(1),
            ])
            .await;
    }

    pub(super) async fn collapse_that_folder(&mut self) {
        self.tree.given(TREE_RS_SELECTED).await;
        self.tree.when(Click(Src)).await;
        self.tree
            .then(&[
                Visible(TreeRs, false),
                Visible(ModRs, false),
                Above(Src, CargoToml),
                Icon(Src, Folder),
                Expanded(Src, false),
                Selected(Src, true),
                Text(Index, "Selected Index: 3"),
                Text(Path, "Selected: gpui-component/crates/component/src"),
            ])
            .await;
    }

    pub(super) async fn press_escape_closes_menu(&mut self) {
        self.tree.given(TREE_RS_MENU).await;
        self.tree
            .given_observations(&[Visible(Open, true), Visible(CopyName, false)])
            .await;
        self.tree.when(Press(Escape)).await;
        self.tree
            .then(&[
                Visible(Open, false),
                Visible(Delete, false),
                CommandCount(0),
                Focused(TreeRs),
                Selected(TreeRs, true),
                Text(Index, "Selected Index: 4"),
            ])
            .await;
    }

    pub(super) async fn read_folder_actions(&mut self) {
        self.tree.given(TREE_RS_SELECTED).await;
        self.tree.when(RightClick(Src)).await;
        self.tree
            .then(&[
                Visible(Open, false),
                Visible(Rename, true),
                Text(RenameShortcut, "Enter"),
                Visible(Copy, true),
                Visible(Divider, true),
                Visible(Delete, true),
                Above(Rename, Copy),
                Above(Copy, Divider),
                Above(Divider, Delete),
                Visible(CopyName, false),
                Selected(TreeRs, true),
                Text(Index, "Selected Index: 4"),
            ])
            .await;
    }

    pub(super) async fn choose_delete_on_sample(&mut self) {
        self.tree.given(TREE_RS_MENU).await;
        self.tree.when(Click(Delete)).await;
        self.tree
            .then(&[
                Log("Deleting: tree.rs (gpui-component/crates/component/src/tree.rs)"),
                CommandCount(1),
                Visible(Open, false),
                Visible(Delete, false),
                Selected(TreeRs, true),
                Text(Index, "Selected Index: 4"),
            ])
            .await;
    }

    pub(super) async fn select_the_only_browser_root(&mut self) {
        self.tree.given(DETAIL).await;
        self.tree.when(Activate(SelectRoot)).await;
        self.tree
            .then(&[
                Expanded(GpuiComponent, true),
                Selected(GpuiComponent, true),
                Text(Index, "Selected Index: 0"),
                Text(Path, "Selected: gpui-component"),
            ])
            .await;
    }

    pub(super) async fn distinguish_display_parent_from_file_path(&mut self) {
        self.tree.given(SRC_OPEN).await;
        self.tree.when(Click(ModRs)).await;
        self.tree
            .then(&[
                Selected(ModRs, true),
                Selected(TreeRs, false),
                Expanded(Src, true),
                IndentDelta(ModRs, Src, 16.0),
                Text(Index, "Selected Index: 5"),
                Text(
                    Path,
                    "Selected: gpui-component/crates/component/src/list/mod.rs",
                ),
            ])
            .await;
    }

    pub(super) async fn selecting_ui_reports_component_path(&mut self) {
        self.tree.given(DETAIL).await;
        self.tree.given(&[Focus(Ui)]).await;
        self.tree.when(Press(Space)).await;
        self.tree
            .then(&[
                Expanded(Ui, true),
                Selected(Ui, true),
                Text(Index, "Selected Index: 2"),
                Text(Path, "Selected: gpui-component/crates/component"),
            ])
            .await;
    }

    pub(super) async fn expand_story_reveals_tree_story_and_gallery(&mut self) {
        self.tree.given(DETAIL).await;
        self.tree.when(Click(Story)).await;
        self.tree
            .then(&[
                Expanded(Story, true),
                Visible(TreeStoryRs, true),
                Visible(GalleryRs, true),
                Above(TreeStoryRs, GalleryRs),
                IndentDelta(TreeStoryRs, Story, 16.0),
                IndentDelta(GalleryRs, Story, 16.0),
            ])
            .await;
    }

    pub(super) async fn keyboard_navigation_expands_moves_and_collapses(&mut self) {
        self.tree.given(DETAIL).await;
        self.tree.given(&[Focus(Src)]).await;
        self.tree.when(Press(Right)).await;
        self.tree
            .then(&[Expanded(Src, true), Visible(TreeRs, true)])
            .await;

        self.tree.given(&[Focus(Src)]).await;
        self.tree.when(Press(Right)).await;
        self.tree.then(&[Focused(TreeRs)]).await;

        self.tree.when(Press(Down)).await;
        self.tree.then(&[Focused(ModRs)]).await;

        self.tree.when(Press(Up)).await;
        self.tree.then(&[Focused(TreeRs)]).await;

        self.tree.when(Press(Left)).await;
        self.tree.then(&[Focused(Src)]).await;

        self.tree.when(Press(Left)).await;
        self.tree
            .then(&[Expanded(Src, false), Visible(TreeRs, false)])
            .await;
    }

    pub(super) async fn keyboard_menu_navigation_reaches_copy_path_and_escapes(&mut self) {
        self.tree.given(KEYBOARD_COPY_PATH).await;
        self.tree.then(&[Focused(CopyPath)]).await;

        self.tree.when(Press(Escape)).await;
        self.tree
            .then(&[
                Focused(Copy),
                Visible(CopyName, false),
                Visible(Rename, true),
            ])
            .await;

        self.tree.when(Press(Escape)).await;
        self.tree
            .then(&[
                Visible(Open, false),
                Focused(TreeRs),
                CommandCount(0),
            ])
            .await;

        self.tree
            .given(&[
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
                Log("Copying path: gpui-component/crates/component/src/tree.rs"),
                CommandCount(1),
                Focused(TreeRs),
                Visible(Open, false),
            ])
            .await;
    }

    pub(super) async fn secondary_click_preserves_selection_and_targets_clicked_folder(&mut self) {
        self.tree.given(TREE_RS_SELECTED).await;
        self.tree.given(&[RightClick(Src), Click(Copy)]).await;
        self.tree.when(Click(CopyPath)).await;
        self.tree
            .then(&[
                Log("Copying path: gpui-component/crates/component/src"),
                CommandCount(1),
                Selected(TreeRs, true),
                Selected(Src, false),
                Focused(Src),
                Visible(Delete, false),
            ])
            .await;
    }

    pub(super) async fn back_restores_gallery_filter_and_closes_menus(&mut self) {
        self.tree.given(PREVIEW).await;
        self.tree
            .given(&[
                Activate(TreeCard),
                Click(Src),
                Click(TreeRs),
                RightClick(TreeRs),
                Activate(Copy),
            ])
            .await;
        self.tree.when(Activate(Back)).await;
        self.tree
            .then(&[
                Value(ComponentSearch, "tree"),
                Focused(TreeCard),
                Selected(TreeRs, true),
                Visible(Open, false),
                Visible(CopyPath, false),
            ])
            .await;
    }
}
