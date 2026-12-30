use super::super::super::protocol::{IconKind, Input, Item, Key, TreePanel};
use crate::simulated_tree::{click, drag_away_from_folder, open, secondary_click};
use foundation_ui_native::desktop::HeadlessDesktop;
use std::future::{ready, Future};

pub(crate) struct SimulatedTree<const SERVER: bool>(DesktopTree);

pub(crate) struct DesktopTree {
    app: HeadlessDesktop,
    preview: bool,
}

impl<const SERVER: bool> SimulatedTree<SERVER> {
    pub(crate) async fn setup() -> Self {
        Self(DesktopTree {
            app: open(SERVER).await,
            preview: false,
        })
    }

    pub(crate) fn driver(&mut self) -> &mut DesktopTree {
        &mut self.0
    }
}

impl DesktopTree {
    fn name(&self, item: Item) -> String {
        use Item::*;
        let name = match item {
            Components => return "catalog-components".into(),
            TreeCard => return "Tree".into(),
            Back => return "panel-back".into(),
            ComponentSearch => return "component-search".into(),
            SelectRoot => "select-item",
            Title => "title",
            Instructions => "instructions",
            TreeFrame => "rows",
            GpuiComponent => "select-gpui-component",
            Crates => "select-crates",
            Ui => "select-ui",
            Src => "select-src",
            TreeRs => "select-tree-rs",
            ModRs => "select-mod-rs",
            CargoToml => "select-cargo-toml",
            Story => "select-story",
            TreeStoryRs => "select-tree_story-rs",
            GalleryRs => "select-gallery-rs",
            ReadmeMd => "select-readme-md",
            Open => "open",
            Rename => "rename",
            RenameShortcut => "rename-shortcut",
            Copy => "copy",
            CopyArrow => "copy-arrow",
            CopyName => "copy-name",
            CopyPath => "copy-path",
            Divider => "delete-divider",
            Delete => "delete",
            Index => "index",
            Path => "path",
            Result => "last-action",
            Count => "action-count",
        };
        if self.preview {
            format!("gallery-tree-{name}")
        } else {
            format!("tree-{name}")
        }
    }
}

impl TreePanel for DesktopTree {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        match input {
            Input::Activate(item) => {
                let name = self.name(item);
                if !self.app.enter_named(&name) {
                    return ready(false);
                }
                match item {
                    Item::Components | Item::Back => self.preview = true,
                    Item::TreeCard => self.preview = false,
                    _ => {}
                }
            }
            Input::Focus(item) => {
                let name = self.name(item);
                return ready(self.app.focus_named(&name));
            }
            Input::Click(item) => {
                let name = self.name(item);
                click(&mut self.app, &name);
            }
            Input::RightClick(item) => {
                let name = self.name(item);
                secondary_click(&mut self.app, &name);
            }
            Input::DragAwayFromSrc => drag_away_from_folder(&mut self.app),
            Input::Key(key) => self.app.press_key(match key {
                Key::Enter => "enter",
                Key::Space => "space",
                Key::Left => "left",
                Key::Right => "right",
                Key::Up => "up",
                Key::Down => "down",
                Key::Escape => "escape",
                Key::ContextMenu => "shift-f10",
            }),
            Input::Type(item, text) => {
                let name = self.name(item);
                crate::type_into(&mut self.app, &name, text);
            }
            Input::SeedClipboard(text) => {
                self.app.seed_clipboard(text);
                return ready(true);
            }
        }
        self.app.redraw();
        ready(true)
    }

    fn visible(&mut self, item: Item) -> impl Future<Output = bool> {
        ready(self.app.named_bounds(&self.name(item)).is_some())
    }

    fn selected(&mut self, item: Item) -> impl Future<Output = Option<bool>> {
        ready(self.app.selected_flag(&self.name(item)))
    }

    fn expanded(&mut self, item: Item) -> impl Future<Output = Option<bool>> {
        ready(self.app.named_expanded(&self.name(item)))
    }

    fn focused(&mut self, item: Item) -> impl Future<Output = bool> {
        ready(self.app.focused_name().as_deref() == Some(self.name(item).as_str()))
    }

    fn text(&mut self, item: Item) -> impl Future<Output = Option<String>> {
        let name = self.name(item);
        ready(self.app.named_text(&name))
    }

    fn hidden_text(&mut self, item: Item) -> impl Future<Output = Option<String>> {
        let name = self.name(item);
        ready(self.app.hidden_text(&name))
    }

    fn value(&mut self, item: Item) -> impl Future<Output = Option<String>> {
        let name = self.name(item);
        ready(self.app.named_value(&name))
    }

    fn icon(&mut self, item: Item) -> impl Future<Output = Option<IconKind>> {
        let icon_name = format!("{}-icon", self.name(item));
        let kind = self
            .app
            .image_source(&icon_name)
            .and_then(|source| match source.as_str() {
                s if s.ends_with("folder-open.svg") => Some(IconKind::FolderOpen),
                s if s.ends_with("folder.svg") => Some(IconKind::Folder),
                s if s.ends_with("file.svg") => Some(IconKind::File),
                _ => None,
            });
        ready(kind)
    }

    fn above(&mut self, upper: Item, lower: Item) -> impl Future<Output = bool> {
        let result = self
            .app
            .named_bounds(&self.name(upper))
            .zip(self.app.named_bounds(&self.name(lower)))
            .is_some_and(|(top, bottom)| top.top() < bottom.top());
        ready(result)
    }

    fn indent_delta(&mut self, child: Item, parent: Item) -> impl Future<Output = Option<f32>> {
        let child_icon = format!("{}-icon", self.name(child));
        let parent_icon = format!("{}-icon", self.name(parent));
        let delta = self
            .app
            .named_bounds(&child_icon)
            .zip(self.app.named_bounds(&parent_icon))
            .map(|(child_b, parent_b)| f32::from(child_b.left() - parent_b.left()));
        ready(delta)
    }

    fn clipboard_text(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.app.clipboard_text())
    }
}
