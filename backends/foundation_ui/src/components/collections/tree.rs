//! Keyed file tree state, input handling, context menu, and rendering.

use alloc::{
    borrow::Cow,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};

use foundation_ui_traits::{Html, HtmlText};

use super::{named, text};
use crate::components::{
    fields::FOCUS_ON_UPDATE_CLASS,
    menus::{Menu, MenuCommand, MenuEntry},
    navigation::{Separator, SeparatorAxis},
    overlays::Popover,
    visuals::Icon,
    Button, CancelButton,
};

/// Asset paths and styling for tree row icons.
#[derive(Clone, Debug)]
pub struct TreeIcons {
    /// Asset path for a closed folder.
    pub folder: Cow<'static, str>,
    /// Asset path for an expanded folder.
    pub folder_open: Cow<'static, str>,
    /// Asset path for a leaf file.
    pub file: Cow<'static, str>,
    /// Utility classes applied to each icon.
    pub classes: Cow<'static, str>,
    /// Square icon size in logical pixels.
    pub size: u8,
}

impl TreeIcons {
    fn render(&self, key: &str, folder: bool, expanded: bool) -> Html {
        let asset = match (folder, expanded) {
            (true, true) => self.folder_open.as_ref(),
            (true, false) => self.folder.as_ref(),
            (false, _) => self.file.as_ref(),
        };
        let mut glyph = Icon::new(format!("{key}-icon"), "")
            .with_utility_classes(format!("icon-tint {}", self.classes))
            .render(String::from(asset));
        let side = self.size.to_string();
        for attr in ["width", "height"] {
            glyph.attributes.push((attr.into(), side.clone().into()));
        }
        glyph
    }
}

/// A selectable row in a tree. The key must be unique within the tree.
#[derive(Clone, Debug)]
pub struct TreeEntry {
    key: String,
    label: HtmlText,
    path: Option<String>,
    children: Vec<Self>,
    icon: Option<Html>,
    expanded: bool,
    enabled: bool,
}

impl TreeEntry {
    /// Create a named tree row.
    #[must_use]
    pub fn new(key: impl Into<String>, label: impl Into<HtmlText>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            path: None,
            children: Vec::new(),
            icon: None,
            expanded: false,
            enabled: true,
        }
    }

    /// Set the canonical path or identifier when it differs from the display label.
    #[must_use]
    pub fn with_path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }

    /// Control whether this entry accepts selection and expansion.
    #[must_use]
    pub const fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Show a decorative icon before the entry label.
    #[must_use]
    pub fn with_icon(mut self, icon: Html) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Control whether this branch starts expanded.
    #[must_use]
    pub const fn with_expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    /// Add a child in display order.
    #[must_use]
    pub fn with_child(mut self, child: Self) -> Self {
        self.children.push(child);
        self
    }

    /// Return the unique row key.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.key
    }

    /// Return the visible row label.
    #[must_use]
    pub fn label(&self) -> &str {
        self.label.as_ref()
    }

    /// Return the canonical path, falling back to the visible label.
    #[must_use]
    pub fn path(&self) -> &str {
        self.path.as_deref().unwrap_or_else(|| self.label.as_ref())
    }

    /// Return true when this entry has child rows.
    #[must_use]
    pub const fn is_folder(&self) -> bool {
        !self.children.is_empty()
    }

    /// Return true when this branch is expanded.
    #[must_use]
    pub const fn is_expanded(&self) -> bool {
        self.expanded
    }

    /// Return the direct child rows in display order.
    #[must_use]
    pub fn children(&self) -> &[Self] {
        &self.children
    }
}

/// Command choices exposed by a file tree context menu.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TreeContextCommand {
    /// Open a file row.
    Open,
    /// Request a rename for a row.
    Rename,
    /// Copy the display name of a row.
    CopyName,
    /// Copy the canonical path of a row.
    CopyPath,
    /// Request deletion of a row.
    Delete,
}

/// Open state of a file tree context menu and its Copy submenu.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum TreeMenuState {
    /// No menu is open.
    #[default]
    Closed,
    /// The primary context menu is open for the named row key.
    Actions(String),
    /// The Copy submenu is open for the named row key.
    Copy(String),
}

impl TreeMenuState {
    /// Return the targeted row key when any menu is open.
    #[must_use]
    pub fn target(&self) -> Option<&str> {
        match self {
            Self::Closed => None,
            Self::Actions(row) | Self::Copy(row) => Some(row),
        }
    }

    /// Return true when the Copy submenu is open.
    #[must_use]
    pub const fn is_copy_open(&self) -> bool {
        matches!(self, Self::Copy(_))
    }

    /// Open the primary context menu for a row.
    pub fn open(&mut self, row: impl Into<String>) {
        *self = Self::Actions(row.into());
    }

    /// Toggle the Copy submenu. Return false when the primary menu is closed.
    pub fn toggle_copy(&mut self) -> bool {
        match self {
            Self::Actions(row) => {
                *self = Self::Copy(row.clone());
                true
            }
            Self::Copy(row) => {
                *self = Self::Actions(row.clone());
                true
            }
            Self::Closed => false,
        }
    }

    /// Close all open tree menus.
    pub fn close(&mut self) {
        *self = Self::Closed;
    }
}

/// Diagnostic payload emitted when a user invokes a tree command.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TreeCommandEvent {
    /// The command that ran.
    pub command: TreeContextCommand,
    /// The unique key of the targeted row.
    pub key: String,
    /// The visible display label of the targeted row.
    pub label: String,
    /// The canonical path of the targeted row.
    pub path: String,
}

impl TreeCommandEvent {
    /// Format the standard diagnostic log line for this command.
    #[must_use]
    pub fn log_line(&self) -> String {
        match self.command {
            TreeContextCommand::Open => format!("Opening: {} ({})", self.label, self.path),
            TreeContextCommand::Rename => format!("Renaming: {} ({})", self.label, self.path),
            TreeContextCommand::CopyName => format!("Copying name: {}", self.label),
            TreeContextCommand::CopyPath => format!("Copying path: {}", self.path),
            TreeContextCommand::Delete => format!("Deleting: {} ({})", self.label, self.path),
        }
    }
}

/// Result of applying a row, keyboard, or context menu input to a [`Tree`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TreeInputOutcome {
    /// The input did not change tree state.
    Unchanged,
    /// Tree selection, expansion, or menu state changed.
    Updated,
    /// A diagnostic command ran for the targeted entry.
    Command(TreeCommandEvent),
}

/// Translated labels for [`Tree::render_context_menu`].
#[derive(Clone, Debug)]
pub struct TreeContextMenuLabels {
    /// Accessible menu title.
    pub title: HtmlText,
    /// Label for the Open command on files.
    pub open: HtmlText,
    /// Label for the Rename command.
    pub rename: HtmlText,
    /// Shortcut hint shown beside Rename.
    pub rename_shortcut: HtmlText,
    /// Label for the Copy submenu trigger.
    pub copy: HtmlText,
    /// Label for the Copy Name command.
    pub copy_name: HtmlText,
    /// Label for the Copy Path command.
    pub copy_path: HtmlText,
    /// Label for the Delete command.
    pub delete: HtmlText,
    /// Accessible label for the hidden Escape cancel button.
    pub close: HtmlText,
}

/// Action bindings and styling for [`Tree::render_context_menu`].
#[derive(Clone, Debug)]
pub struct TreeContextMenuConfig {
    /// Element prefix for menu control IDs (for example `"tree"`).
    pub prefix: Cow<'static, str>,
    /// Action reference invoked by menu commands.
    pub action: Cow<'static, str>,
    /// Prefix for command values (for example `"Tree:"`).
    pub value_prefix: Cow<'static, str>,
    /// Asset path for the trailing submenu chevron icon.
    pub arrow_asset: Cow<'static, str>,
    /// Attach signed state for server-backed commands.
    pub attach_state: bool,
}

/// A keyed tree with retained selection and explicit expansion.
#[derive(Clone, Debug)]
pub struct Tree {
    name: Cow<'static, str>,
    action: Cow<'static, str>,
    entries: Vec<TreeEntry>,
    selected: Option<String>,
    expansion: Option<TreeExpansion>,
    icons: Option<TreeIcons>,
    file_rows: bool,
    context_action: Option<Cow<'static, str>>,
}

#[derive(Clone, Debug)]
struct TreeExpansion {
    action: Cow<'static, str>,
    open_label: HtmlText,
    close_label: HtmlText,
}

impl Tree {
    /// Create the root entries in reading order.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        entries: impl IntoIterator<Item = TreeEntry>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            action: action.into(),
            entries: entries.into_iter().collect(),
            selected: None,
            expansion: None,
            icons: None,
            file_rows: false,
            context_action: None,
        }
    }

    /// Enable file row input. A pointer click sends the row key.
    /// Space sends `select:key`. Enter sends `rename:key` for the selected row.
    #[must_use]
    pub const fn with_file_rows(mut self) -> Self {
        self.file_rows = true;
        self
    }

    /// Supply automatic folder, open-folder, and file icons for every row.
    #[must_use]
    pub fn with_icons(mut self, icons: TreeIcons) -> Self {
        self.icons = Some(icons);
        self
    }

    /// Bind a named folder control to the application expansion action.
    #[must_use]
    pub fn with_expansion_action(
        mut self,
        action: impl Into<Cow<'static, str>>,
        open_label: impl Into<HtmlText>,
        close_label: impl Into<HtmlText>,
    ) -> Self {
        self.expansion = Some(TreeExpansion {
            action: action.into(),
            open_label: open_label.into(),
            close_label: close_label.into(),
        });
        self
    }

    /// Bind the desktop context input to a named action that receives the entry key.
    #[must_use]
    pub fn with_context_action(mut self, action: impl Into<Cow<'static, str>>) -> Self {
        self.context_action = Some(action.into());
        self
    }

    /// Update the row action reference before rendering.
    pub fn set_action(&mut self, action: impl Into<Cow<'static, str>>) {
        self.action = action.into();
    }

    /// Expand the visible parent and expose its children.
    pub fn expand(&mut self, key: &str) -> bool {
        set_expanded(&mut self.entries, key, true)
    }

    /// Collapse the visible parent and keep its child's selection and open descendants.
    pub fn collapse(&mut self, key: &str) -> bool {
        set_expanded(&mut self.entries, key, false)
    }

    /// Toggle expansion on a visible folder while preserving open descendants.
    pub fn toggle(&mut self, key: &str) -> bool {
        toggle_expanded(&mut self.entries, key)
    }

    /// Select a visible entry that differs from the current selection.
    pub fn select(&mut self, key: &str) -> bool {
        if self.selected.as_deref() == Some(key) || !visible_tree_entry(&self.entries, key) {
            return false;
        }
        self.selected = Some(String::from(key));
        true
    }

    /// Select a top-level root entry by index without changing its expanded state.
    pub fn select_root_at(&mut self, index: usize) -> bool {
        let Some(root) = self.entries.get(index) else {
            return false;
        };
        if !root.enabled {
            return false;
        }
        self.selected = Some(root.key.clone());
        true
    }

    /// Return the number of top-level root entries.
    #[must_use]
    pub const fn root_count(&self) -> usize {
        self.entries.len()
    }

    /// Return true when a key exists anywhere in the tree.
    #[must_use]
    pub fn contains(&self, key: &str) -> bool {
        self.entry(key).is_some()
    }

    /// Return true when the key refers to a folder with child rows.
    #[must_use]
    pub fn is_folder(&self, key: &str) -> bool {
        self.entry(key).is_some_and(TreeEntry::is_folder)
    }

    /// Look up any entry in the tree by key.
    #[must_use]
    pub fn entry(&self, key: &str) -> Option<&TreeEntry> {
        find_entry(&self.entries, key)
    }

    /// Return the selected key even when its branch is closed.
    #[must_use]
    pub fn selected(&self) -> Option<&str> {
        self.selected.as_deref()
    }

    /// Return the selected entry when it is currently visible.
    #[must_use]
    pub fn visible_selected_entry(&self) -> Option<&TreeEntry> {
        let key = self.selected()?;
        visible_tree_entry(&self.entries, key)
            .then(|| self.entry(key))
            .flatten()
    }

    /// Return the zero-based position in the visible row order.
    #[must_use]
    pub fn selected_index(&self) -> Option<usize> {
        fn find(rows: &[TreeEntry], key: &str, index: &mut usize) -> Option<usize> {
            for entry in rows {
                if entry.key == key {
                    return Some(*index);
                }
                *index += 1;
                if entry.expanded {
                    if let Some(position) = find(&entry.children, key, index) {
                        return Some(position);
                    }
                }
            }
            None
        }
        find(&self.entries, self.selected()?, &mut 0)
    }

    /// Apply a row click, keyboard action, root pick, or context-menu trigger.
    ///
    /// Return `None` when the input does not match a valid entry or operation.
    pub fn apply_input(
        &mut self,
        menu: &mut TreeMenuState,
        value: &str,
        choose_root_index: impl FnOnce(usize) -> Option<usize>,
    ) -> Option<TreeInputOutcome> {
        let (operation, row) = value.split_once(':').unwrap_or(("click", value));
        match operation {
            "context" if self.contains(row) => {
                menu.open(row);
                return Some(TreeInputOutcome::Updated);
            }
            "rename" if self.selected() == Some(row) => {
                let entry = self.entry(row)?;
                let event = TreeCommandEvent {
                    command: TreeContextCommand::Rename,
                    key: entry.key.clone(),
                    label: entry.label().to_string(),
                    path: entry.path().to_string(),
                };
                menu.close();
                return Some(TreeInputOutcome::Command(event));
            }
            "expand" if self.is_folder(row) => {
                self.expand(row);
            }
            "collapse" if self.is_folder(row) => {
                self.collapse(row);
            }
            "choose" if row == "root" => {
                let count = self.root_count();
                if count == 0 {
                    menu.close();
                    return Some(TreeInputOutcome::Unchanged);
                }
                let index = if count == 1 {
                    0
                } else {
                    choose_root_index(count)? % count
                };
                self.select_root_at(index);
            }
            "click" | "select" if self.contains(row) => {
                if operation == "click" && self.is_folder(row) {
                    self.toggle(row);
                }
                self.selected = Some(String::from(row));
            }
            _ => return None,
        }
        menu.close();
        Some(TreeInputOutcome::Updated)
    }

    /// Apply a context-menu command (`close-menu`, `copy`, `open`, `rename`, `copy-name`, `copy-path`, `delete`).
    ///
    /// Return `None` when the command is unavailable for the current menu state.
    pub fn apply_menu_command(
        &self,
        menu: &mut TreeMenuState,
        command: &str,
    ) -> Option<TreeInputOutcome> {
        match command {
            "close-menu" => {
                menu.close();
                Some(TreeInputOutcome::Updated)
            }
            "copy" => menu.toggle_copy().then_some(TreeInputOutcome::Updated),
            action => {
                let target = menu.target()?.to_string();
                let copying = menu.is_copy_open();
                let entry = self.entry(&target)?;
                let choice = match action {
                    "open" if !entry.is_folder() => TreeContextCommand::Open,
                    "rename" => TreeContextCommand::Rename,
                    "copy-name" if copying => TreeContextCommand::CopyName,
                    "copy-path" if copying => TreeContextCommand::CopyPath,
                    "delete" => TreeContextCommand::Delete,
                    _ => return None,
                };
                let event = TreeCommandEvent {
                    command: choice,
                    key: entry.key.clone(),
                    label: entry.label().to_string(),
                    path: entry.path().to_string(),
                };
                menu.close();
                Some(TreeInputOutcome::Command(event))
            }
        }
    }

    /// Render the selection footer showing index and canonical path for a visible selection.
    #[must_use]
    pub fn render_selection_details(
        &self,
        index_id: impl Into<HtmlText>,
        path_id: impl Into<HtmlText>,
        format_index: impl FnOnce(usize) -> HtmlText,
        format_path: impl FnOnce(&str) -> HtmlText,
    ) -> Option<Html> {
        let entry = self.visible_selected_entry()?;
        let index = self.selected_index()?;
        let mut footer = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("spacing".into(), "12".into()),
                ("class".into(), "kit-tree-footer".into()),
            ],
            false,
        );
        let mut index_text = text(format_index(index));
        index_text.attributes.push(("id".into(), index_id.into()));
        index_text
            .attributes
            .push(("class".into(), "kit-tree-index".into()));
        let mut path_text = text(format_path(entry.path()));
        path_text.attributes.push(("id".into(), path_id.into()));
        path_text
            .attributes
            .push(("class".into(), "tree-file-secondary".into()));
        footer.children.extend([index_text, path_text]);
        Some(footer)
    }

    /// Render the context menu popover for the current [`TreeMenuState`].
    #[must_use]
    pub fn render_context_menu(
        &self,
        menu: &TreeMenuState,
        config: &TreeContextMenuConfig,
        labels: TreeContextMenuLabels,
    ) -> Option<Html> {
        let row = menu.target()?;
        let entry = self.entry(row)?;
        let prefix = config.prefix.as_ref();
        let commands =
            render_menu_commands(entry.is_folder(), menu.is_copy_open(), config, &labels);
        let close = render_menu_cancel(prefix, config, labels.close);

        let mut panel = Html::view_element(
            "Stack",
            vec![
                ("class".into(), "kit-tree-menu-panel".into()),
                ("spacing".into(), "2".into()),
            ],
            false,
        );
        panel.children.extend([commands, close]);

        let mut popup =
            Popover::new(format!("{prefix}-file-menu"), labels.title).with_anchor(row.to_string());
        popup.open();
        popup.render(panel)
    }

    /// Render the visible tree in depth-first order.
    #[must_use]
    pub fn render(&self) -> Html {
        let mut tree = named("List", self.name.clone(), None);
        let class = if self.file_rows {
            "collection-tree file-tree"
        } else {
            "collection-tree"
        };
        tree.attributes.push(("class".into(), class.into()));
        self.render_entries(&self.entries, &mut tree.children, 0);
        tree
    }

    fn render_entries(&self, entries: &[TreeEntry], output: &mut Vec<Html>, depth: usize) {
        for entry in entries {
            let mut button =
                Button::new(entry.key.clone(), entry.label.clone(), self.action.clone())
                    .append_class("tree-item")
                    .with_value(entry.key.clone())
                    .with_selected(self.selected() == Some(entry.key.as_str()));
            if self.file_rows {
                button = button
                    .with_utility_classes(format!("tree-item tree-file-row tree-depth-{depth}"));
            }
            let icon = entry.icon.clone().or_else(|| {
                self.icons
                    .as_ref()
                    .map(|icons| icons.render(&entry.key, entry.is_folder(), entry.expanded))
            });
            let has_icon = icon.is_some();
            let mut row = if let Some(icon) = icon {
                let mut label = text(entry.label.clone());
                label
                    .attributes
                    .push(("id".into(), format!("{}-label", entry.key).into()));
                let mut face = Html::view_element(
                    "Stack",
                    vec![
                        ("axis".into(), "horizontal".into()),
                        ("align".into(), "center".into()),
                        ("spacing".into(), "8".into()),
                    ],
                    false,
                );
                face.children.extend([icon, label]);
                button.render_with_content(face, entry.enabled)
            } else {
                button.render(entry.enabled)
            };
            let expansion = self
                .expansion
                .as_ref()
                .filter(|_| !entry.children.is_empty());
            let context = self
                .context_action
                .as_ref()
                .filter(|_| entry.enabled)
                .map(|action| {
                    let mut context = Button::new(
                        format!("{}-context", entry.key),
                        entry.label.clone(),
                        action.clone(),
                    )
                    .append_class("tree-context")
                    .with_value(format!("context:{}", entry.key))
                    .render(true);
                    context.attributes.push(("hidden".into(), "true".into()));
                    context
                });
            if expansion.is_none() && context.is_none() {
                output.push(row);
                if entry.expanded {
                    self.render_entries(&entry.children, output, depth + 1);
                }
                continue;
            }
            let mut branch =
                Html::view_element("Stack", vec![("class".into(), "tree-branch".into())], false);
            if let Some(expansion) = expansion {
                let (operation, label) = if entry.expanded {
                    ("collapse", expansion.close_label.clone())
                } else {
                    ("expand", expansion.open_label.clone())
                };
                let mut toggle = Button::new(
                    format!("{}-expansion", entry.key),
                    label,
                    expansion.action.clone(),
                )
                .append_class("tree-toggle")
                .with_value(format!("{operation}:{}", entry.key))
                .render(entry.enabled);
                if self.file_rows {
                    toggle.attributes.push(("hidden".into(), "true".into()));
                }
                let trigger = if has_icon {
                    &mut row.children[0]
                } else {
                    &mut row
                };
                trigger.attributes.push((
                    "expanded".into(),
                    if entry.expanded { "true" } else { "false" }.into(),
                ));
                branch.children.extend([row, toggle]);
            } else {
                branch.children.push(row);
            }
            branch.children.extend(context);
            if entry.expanded {
                self.render_entries(&entry.children, &mut branch.children, depth + 1);
            }
            output.push(branch);
        }
    }
}

fn find_entry<'a>(entries: &'a [TreeEntry], key: &str) -> Option<&'a TreeEntry> {
    for entry in entries {
        if entry.key == key {
            return Some(entry);
        }
        if let Some(found) = find_entry(&entry.children, key) {
            return Some(found);
        }
    }
    None
}

fn visible_tree_entry(entries: &[TreeEntry], key: &str) -> bool {
    entries.iter().any(|entry| {
        entry.enabled
            && (entry.key == key || (entry.expanded && visible_tree_entry(&entry.children, key)))
    })
}

fn set_expanded(entries: &mut [TreeEntry], key: &str, expanded: bool) -> bool {
    for entry in entries {
        if entry.key == key
            && entry.enabled
            && !entry.children.is_empty()
            && entry.expanded != expanded
        {
            entry.expanded = expanded;
            return true;
        }
        if entry.enabled && entry.expanded && set_expanded(&mut entry.children, key, expanded) {
            return true;
        }
    }
    false
}

fn toggle_expanded(entries: &mut [TreeEntry], key: &str) -> bool {
    for entry in entries {
        if entry.key == key && entry.enabled && !entry.children.is_empty() {
            entry.expanded = !entry.expanded;
            return true;
        }
        if entry.enabled && entry.expanded && toggle_expanded(&mut entry.children, key) {
            return true;
        }
    }
    false
}

fn menu_command(config: &TreeContextMenuConfig, command: &str, label: HtmlText) -> MenuCommand {
    let cmd = MenuCommand::new(
        format!("{}-{command}", config.prefix),
        label,
        config.action.clone(),
        format!("{}{command}", config.value_prefix),
    );
    if config.attach_state {
        cmd.with_action_state()
    } else {
        cmd
    }
}

fn render_menu_commands(
    is_folder: bool,
    copy_open: bool,
    config: &TreeContextMenuConfig,
    labels: &TreeContextMenuLabels,
) -> Html {
    let prefix = config.prefix.as_ref();
    let mut arrow = Icon::new(format!("{prefix}-copy-arrow"), "")
        .with_utility_classes("icon-tint kit-tree-menu-arrow")
        .render(config.arrow_asset.clone());
    for attr in ["width", "height"] {
        arrow.attributes.push((attr.into(), "14".into()));
    }
    let mut copy_face = menu_row_stack();
    copy_face.children.extend([
        classed_text(labels.copy.clone(), "kit-tree-menu-label", None),
        menu_spacer(),
        arrow,
    ]);

    let mut copy_trigger = Button::new(
        format!("{prefix}-copy"),
        labels.copy.clone(),
        config.action.clone(),
    )
    .with_value(format!("{}copy", config.value_prefix));
    if config.attach_state {
        copy_trigger = copy_trigger.with_action_state();
    }
    let submenu = Menu::new(
        format!("{prefix}-copy-menu"),
        labels.copy.clone(),
        copy_trigger,
        vec![
            MenuEntry::Command(menu_command(config, "copy-name", labels.copy_name.clone())),
            MenuEntry::Command(menu_command(config, "copy-path", labels.copy_path.clone())),
        ],
    )
    .with_trigger_content(copy_face);

    let mut body = Html::view_element("Stack", Vec::new(), false);

    let mut rename_face = menu_row_stack();
    rename_face.children.extend([
        classed_text(labels.rename.clone(), "kit-tree-menu-label", None),
        menu_spacer(),
        classed_text(
            labels.rename_shortcut.clone(),
            "kit-tree-menu-shortcut",
            Some(format!("{prefix}-rename-shortcut")),
        ),
    ]);
    let mut rename_item =
        menu_command(config, "rename", labels.rename.clone()).render_with_content(rename_face);

    if is_folder {
        if let Some(trigger) = rename_item.children.first_mut() {
            append_class(trigger, FOCUS_ON_UPDATE_CLASS);
        }
        body.children.push(rename_item);
    } else {
        let mut open_item = menu_command(config, "open", labels.open.clone()).render();
        append_class(&mut open_item, FOCUS_ON_UPDATE_CLASS);
        body.children.push(open_item);
        body.children.push(rename_item);
    }

    let divider = Separator::new(
        format!("{prefix}-delete-divider"),
        SeparatorAxis::Horizontal,
        false,
    )
    .with_utility_classes("tree-file-divider")
    .render(None);
    body.children.extend([
        submenu.render(copy_open),
        divider,
        menu_command(config, "delete", labels.delete.clone()).render(),
    ]);

    let mut popover = Popover::new(format!("{prefix}-commands"), labels.title.clone())
        .with_utility_classes("menu-entries tree-file-commands");
    popover.open();
    let mut commands = popover.render(body).expect("Open tree commands popover");
    if let Some(inner) = commands.children.pop() {
        commands.children = inner.children;
    }
    commands
}

fn render_menu_cancel(prefix: &str, config: &TreeContextMenuConfig, label: HtmlText) -> Html {
    let mut cancel =
        CancelButton::new(format!("{prefix}-close-menu"), label, config.action.clone())
            .with_value(format!("{}close-menu", config.value_prefix))
            .with_utility_classes("popup-escape-dismiss");
    if config.attach_state {
        cancel = cancel.with_action_state();
    }
    let mut close = cancel.render(true);
    close.attributes.push(("hidden".into(), "true".into()));
    close
}

fn menu_row_stack() -> Html {
    Html::view_element(
        "Stack",
        vec![
            ("axis".into(), "horizontal".into()),
            ("spacing".into(), "8".into()),
            ("align".into(), "center".into()),
            ("class".into(), "kit-tree-menu-row".into()),
        ],
        false,
    )
}

fn menu_spacer() -> Html {
    Html::view_element(
        "Stack",
        vec![("class".into(), "kit-tree-menu-spacer".into())],
        false,
    )
}

fn classed_text(label: HtmlText, class: &'static str, id: Option<String>) -> Html {
    let mut node = text(label);
    if let Some(id) = id {
        node.attributes.push(("id".into(), id.into()));
    }
    node.attributes.push(("class".into(), class.into()));
    node
}

fn append_class(node: &mut Html, class: &str) {
    if let Some((_, existing)) = node
        .attributes
        .iter_mut()
        .find(|(attr, _)| attr.name() == Some("class"))
    {
        *existing = format!("{existing} {class}").into();
    } else {
        node.attributes
            .push(("class".into(), String::from(class).into()));
    }
}
