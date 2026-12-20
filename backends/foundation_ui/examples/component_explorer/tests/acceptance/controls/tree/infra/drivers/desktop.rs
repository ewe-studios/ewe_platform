use super::super::super::protocol::{Input, Item, Key, TreePanel};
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
            RootFilter => "filter",
            Select => "select-item",
            Folder => "select-documents",
            File => "select-brief",
            Notes => "select-notes",
            Disclosure => "select-documents-expansion",
            ToggleDocuments => "open-documents",
            Actions => "actions",
            MenuTitle => "menu-target",
            Open => "open",
            Rename => "rename",
            Copy => "copy",
            CopyName => "copy-name",
            CopyPath => "copy-path",
            Delete => "delete",
            CloseMenu => "close-menu",
            Reset => "reset",
            Current => "current",
            Index => "index",
            Path => "path",
            Result => "last-action",
            Count => "action-count",
            Instructions => "instructions",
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
            Input::DragAwayFromFolder => drag_away_from_folder(&mut self.app),
            Input::Key(key) => self.app.press_key(match key {
                Key::Enter => "enter",
                Key::Space => "space",
                Key::Left => "left",
                Key::Right => "right",
                Key::Down => "down",
                Key::Escape => "escape",
                Key::ContextMenu => "shift-f10",
            }),
            Input::Type(item, text) => {
                let name = self.name(item);
                crate::type_into(&mut self.app, &name, text);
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

    fn value(&mut self, item: Item) -> impl Future<Output = Option<String>> {
        let name = self.name(item);
        ready(self.app.named_value(&name))
    }
}
