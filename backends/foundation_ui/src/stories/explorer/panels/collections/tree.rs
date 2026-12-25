//! Showcase the `foundation_ui` Tree component with the Kit `gpui-component` sample.

use foundation_context::{
    env::{EntropySourceExt, Env},
    Ctx,
};
use foundation_errstacks::ErrorTrace;
use crate::components::collections::{
    Tree, TreeCommandEvent, TreeContextMenuConfig, TreeContextMenuLabels, TreeEntry, TreeIcons,
    TreeInputOutcome, TreeMenuState,
};
use crate::components::Button;
use foundation_ui_runtime::{action::ActionError, view::template_types::Html};

use crate::stories::explorer::document::input_error;

use super::{row_action, sample_actions, Samples};

#[derive(Debug)]
pub(super) struct State {
    tree: Tree,
    menu: TreeMenuState,
    last: Option<TreeCommandEvent>,
    command_count: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            tree: sample_tree(),
            menu: TreeMenuState::Closed,
            last: None,
            command_count: 0,
        }
    }
}

impl State {
    pub(super) fn dismiss_menu(&mut self) {
        self.menu.close();
    }

    pub(super) fn handle_sample_command(
        &mut self,
        command: &str,
    ) -> Result<(), ErrorTrace<ActionError>> {
        let outcome = self
            .tree
            .apply_menu_command(&mut self.menu, command)
            .ok_or_else(|| input_error("Choose an available tree command"))?;
        self.record_outcome(outcome);
        Ok(())
    }

    pub(super) fn change(&mut self, ctx: &Ctx, value: &str) -> Result<(), ErrorTrace<ActionError>> {
        let outcome = self
            .tree
            .apply_input(&mut self.menu, value, |count| {
                let env = ctx.get::<Env>()?;
                let [choice] = env.entropy().fill_new().ok()?;
                Some((choice as usize) % count)
            })
            .ok_or_else(|| input_error("Choose a visible tree item"))?;
        self.record_outcome(outcome);
        Ok(())
    }

    fn record_outcome(&mut self, outcome: TreeInputOutcome) {
        if let TreeInputOutcome::Command(event) = outcome {
            self.last = Some(event);
            self.command_count = self.command_count.saturating_add(1);
        }
    }

    pub(super) fn render<const SERVER: bool>(&self, ctx: &Ctx) -> Html {
        let action = row_action::<SERVER>();
        let mut tree = self.tree.clone();
        tree.set_action(action.clone());
        tree = tree
            .with_expansion_action(
                action.clone(),
                foundation_i18n::text!(ctx, "Expand folder"),
                foundation_i18n::text!(ctx, "Collapse folder"),
            )
            .with_context_action(action.clone());
        let mut rows = sample_actions::with_class(tree.render(), "kit-tree-frame");
        align_tree_row_faces(&mut rows);

        let choose = Button::new(
            "tree-select-item",
            foundation_i18n::text!(ctx, "Select Item"),
            action,
        )
        .with_utility_classes("kit-tree-select-btn center-face")
        .with_value("choose:root");
        let choose = if SERVER {
            choose.with_action_state()
        } else {
            choose
        }
        .render(true);

        let title = foundation_i18n::text!(ctx, "File tree");
        let instructions = foundation_i18n::text!(
            ctx,
            "Press `enter` to rename. Right-click for context menu. The frame shows the tree's keyboard focus."
        );

        let footer = tree.render_selection_details(
            "tree-index",
            "tree-path",
            |index| foundation_i18n::text!(ctx, "Selected Index: {index}", index = index).into(),
            |path| foundation_i18n::text!(ctx, "Selected: {path}", path = path).into(),
        );

        let popup = self.menu.target().and_then(|row| {
            let target = tree.entry(row)?.label();
            let config = TreeContextMenuConfig {
                prefix: "tree".into(),
                action: sample_actions::action::<SERVER, Samples>().into(),
                value_prefix: "Tree/".into(),
                arrow_asset: "/explorer-media/chevron-right.svg".into(),
                attach_state: SERVER,
            };
            let labels = TreeContextMenuLabels {
                title: foundation_i18n::text!(ctx, "Actions for {target}", target = target).into(),
                open: foundation_i18n::text!(ctx, "Open").into(),
                rename: foundation_i18n::text!(ctx, "Rename").into(),
                rename_shortcut: "Enter".into(),
                copy: foundation_i18n::text!(ctx, "Copy").into(),
                copy_name: foundation_i18n::text!(ctx, "Name").into(),
                copy_path: foundation_i18n::text!(ctx, "Path").into(),
                delete: foundation_i18n::text!(ctx, "Delete").into(),
                close: foundation_i18n::text!(ctx, "Close file menu").into(),
            };
            tree.render_context_menu(&self.menu, &config, labels)
        });

        let count = foundation_i18n::text!(ctx, "Commands: {count}", count = self.command_count);
        let last_log = self.last.as_ref().map(|event| {
            let line = event.log_line();
            foundation_ui_runtime::html! { <Text id="tree-last-action" hidden="true">{line}</Text> }
        });

        foundation_ui_runtime::html! {
            <Stack class="kit-tree-root" spacing="12">
                <Stack axis="horizontal" class="kit-tree-toolbar">{choose}</Stack>
                <Stack class="kit-tree-section" spacing="12">
                    <Stack axis="horizontal" spacing="16" class="kit-tree-header">
                        <Text id="tree-title" class="kit-tree-title">{title}</Text>
                        <Text id="tree-instructions" class="kit-tree-instructions">{instructions}</Text>
                    </Stack>
                    <Stack id="tree-section-frame" class="kit-tree-section-frame" align="center">
                        <Stack id="tree-results" class="kit-tree-column" spacing="16">
                            {rows}
                            {footer}
                            {popup}
                            <Text id="tree-action-count" hidden="true">{count}</Text>
                            {last_log}
                        </Stack>
                    </Stack>
                </Stack>
            </Stack>
        }
    }
}

pub(super) fn is_known_row(key: &str) -> bool {
    sample_tree().contains(key)
}

pub(super) fn is_folder(key: &str) -> bool {
    sample_tree().is_folder(key)
}

fn align_tree_row_faces(node: &mut Html) {
    let is_row = node.attributes.iter().any(|(attr, value)| {
        attr.name() == Some("class")
            && value.split_ascii_whitespace().any(|c| c == "tree-file-row")
    });
    if is_row {
        if let Some(face) = node
            .children
            .iter_mut()
            .find(|child| child.tag.as_ref().and_then(|tag| tag.name()) == Some("Stack"))
        {
            if !face
                .attributes
                .iter()
                .any(|(attr, _)| attr.name() == Some("align"))
            {
                face.attributes.push(("align".into(), "center".into()));
            }
        }
    }
    for child in &mut node.children {
        align_tree_row_faces(child);
    }
}

fn sample_tree() -> Tree {
    let entries = [TreeEntry::new("tree-select-gpui-component", "gpui-component")
        .with_path("gpui-component")
        .with_expanded(true)
        .with_child(
            TreeEntry::new("tree-select-crates", "crates")
                .with_path("gpui-component/crates")
                .with_expanded(true)
                .with_child(
                    TreeEntry::new("tree-select-ui", "ui")
                        .with_path("gpui-component/crates/component")
                        .with_expanded(true)
                        .with_child(
                            TreeEntry::new("tree-select-src", "src")
                                .with_path("gpui-component/crates/component/src")
                                .with_child(
                                    TreeEntry::new("tree-select-tree-rs", "tree.rs")
                                        .with_path("gpui-component/crates/component/src/tree.rs"),
                                )
                                .with_child(
                                    TreeEntry::new("tree-select-mod-rs", "mod.rs").with_path(
                                        "gpui-component/crates/component/src/list/mod.rs",
                                    ),
                                ),
                        )
                        .with_child(
                            TreeEntry::new("tree-select-cargo-toml", "Cargo.toml")
                                .with_path("gpui-component/crates/component/Cargo.toml"),
                        ),
                )
                .with_child(
                    TreeEntry::new("tree-select-story", "story")
                        .with_path("gpui-component/crates/story")
                        .with_child(
                            TreeEntry::new("tree-select-tree_story-rs", "tree_story.rs").with_path(
                                "gpui-component/crates/story/src/stories/tree_story.rs",
                            ),
                        )
                        .with_child(
                            TreeEntry::new("tree-select-gallery-rs", "gallery.rs")
                                .with_path("gpui-component/crates/story/src/gallery.rs"),
                        ),
                ),
        )
        .with_child(
            TreeEntry::new("tree-select-readme-md", "README.md")
                .with_path("gpui-component/README.md"),
        )];

    Tree::new("tree-rows", entries, "")
        .with_file_rows()
        .with_icons(TreeIcons {
            folder: "/explorer-media/folder.svg".into(),
            folder_open: "/explorer-media/folder-open.svg".into(),
            file: "/explorer-media/file.svg".into(),
            classes: "kit-tree-icon".into(),
            size: 16,
        })
}
