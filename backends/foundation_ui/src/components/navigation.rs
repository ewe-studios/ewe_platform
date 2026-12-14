//! Named navigation controls for application views.

use alloc::{borrow::Cow, collections::BTreeSet, string::ToString, vec, vec::Vec};
use core::{num::NonZeroUsize, ops::RangeInclusive};

use foundation_ui_traits::{Html, HtmlText};

use super::{Button, Tab};
use crate::shared::tabs::REVEAL_TAB_FOCUS_CLASS;

fn node(tag: &'static str, name: Cow<'static, str>, classes: &'static str) -> Html {
    let mut attributes = vec![("id".into(), name.into())];
    if !classes.is_empty() {
        attributes.push(("class".into(), classes.into()));
    }
    Html::view_element(tag, attributes, false)
}

fn label(text: impl Into<HtmlText>) -> Html {
    let mut node = Html::view_element("Text", vec![], false);
    node.children.push(Html {
        text: Some(text.into()),
        ..Html::new()
    });
    node
}

fn axis(view: &mut Html, value: &'static str) {
    view.attributes.push(("axis".into(), value.into()));
}

/// A named disclosure with a separate trigger and content region.
#[derive(Clone, Debug)]
pub struct Collapsible {
    name: Cow<'static, str>,
    panel: Cow<'static, str>,
    trigger: Button,
    retain_closed: bool,
}

impl Collapsible {
    /// Set the root name, content name, and named trigger.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        panel: impl Into<Cow<'static, str>>,
        trigger: Button,
    ) -> Self {
        Self {
            name: name.into(),
            panel: panel.into(),
            trigger,
            retain_closed: false,
        }
    }

    /// Preserve closed content as hidden nodes until the application reopens it.
    #[must_use]
    pub fn with_retained_content(mut self, retain: bool) -> Self {
        self.retain_closed = retain;
        self
    }

    /// Render the trigger and its available content.
    #[must_use]
    pub fn render(&self, open: bool, enabled: bool, content: Html) -> Html {
        let mut view = node("Stack", self.name.clone(), "collapsible");
        view.children
            .push(self.trigger.clone().with_selected(open).render(enabled));
        if open || self.retain_closed {
            let mut panel = node("Stack", self.panel.clone(), "collapsible-content");
            panel
                .attributes
                .push(("hidden".into(), if open { "false" } else { "true" }.into()));
            panel.children.push(content);
            view.children.push(panel);
        }
        view
    }
}

/// An accordion row with its action, content and availability.
#[derive(Clone, Debug)]
pub struct AccordionItem {
    key: Cow<'static, str>,
    disclosure: Collapsible,
    content: Html,
    enabled: bool,
}

impl AccordionItem {
    /// Pair a stable item key with its disclosure.
    #[must_use]
    pub fn new(key: impl Into<Cow<'static, str>>, disclosure: Collapsible, content: Html) -> Self {
        Self {
            key: key.into(),
            disclosure,
            content,
            enabled: true,
        }
    }

    /// Set whether this item's trigger may change its expansion.
    #[must_use]
    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// An accordion with either single or multiple expansion.
#[derive(Clone, Debug)]
pub struct Accordion {
    name: Cow<'static, str>,
    multiple: bool,
    open: BTreeSet<Cow<'static, str>>,
}

impl Accordion {
    /// Create a closed accordion and set its expansion mode.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, multiple: bool) -> Self {
        Self {
            name: name.into(),
            multiple,
            open: BTreeSet::new(),
        }
    }

    /// Toggle an available row and report whether its expansion changed.
    pub fn toggle(&mut self, items: &[AccordionItem], key: &str) -> bool {
        let Some(item) = items.iter().find(|item| item.key == key && item.enabled) else {
            return false;
        };
        if !self.open.remove(key) {
            if !self.multiple {
                self.open.clear();
            }
            self.open.insert(item.key.clone());
        }
        true
    }

    /// Render the provided items in order with their current expansion.
    #[must_use]
    pub fn render(&self, items: &[AccordionItem]) -> Html {
        let mut view = node("Stack", self.name.clone(), "accordion");
        view.children.extend(items.iter().map(|item| {
            item.disclosure.render(
                self.open.contains(&item.key),
                item.enabled,
                item.content.clone(),
            )
        }));
        view
    }
}

/// A route or a plain location in a breadcrumb.
#[derive(Clone, Debug)]
pub enum BreadcrumbItem {
    /// A named route and its availability.
    Route(Button, bool),
    /// A named location with no activation.
    Location(Cow<'static, str>, HtmlText),
}

/// A sequence of routes leading to the current location.
#[derive(Clone, Debug)]
pub struct Breadcrumb {
    name: Cow<'static, str>,
    right_to_left: bool,
}

impl Breadcrumb {
    /// Set the root name and reading direction.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, right_to_left: bool) -> Self {
        Self {
            name: name.into(),
            right_to_left,
        }
    }

    /// Render each route and plain location in logical order.
    #[must_use]
    pub fn render(&self, path: &[BreadcrumbItem]) -> Html {
        let mut view = node("Stack", self.name.clone(), "breadcrumb");
        axis(&mut view, "horizontal");
        let (direction, divider) = if self.right_to_left {
            ("rtl", "‹")
        } else {
            ("ltr", "›")
        };
        view.attributes.push(("dir".into(), direction.into()));
        for item in path {
            if !view.children.is_empty() {
                view.children.push(label(divider));
            }
            let child = match item {
                BreadcrumbItem::Route(button, enabled) => button.render(*enabled),
                BreadcrumbItem::Location(name, title) => {
                    let mut location = node("Text", name.clone(), "");
                    location.children.push(Html {
                        text: Some(title.clone()),
                        ..Html::new()
                    });
                    location
                }
            };
            view.children.push(child);
        }
        view
    }
}

/// A labelled group with independent child controls.
#[derive(Clone, Debug)]
pub struct GroupBox {
    name: Cow<'static, str>,
    title: Option<HtmlText>,
    classes: &'static str,
}

impl GroupBox {
    /// Set the group name and optional title.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, title: Option<HtmlText>) -> Self {
        Self {
            name: name.into(),
            title,
            classes: "group-box",
        }
    }

    /// Set the group style classes.
    #[must_use]
    pub fn with_style(mut self, classes: &'static str) -> Self {
        self.classes = classes;
        self
    }

    /// Render the title, content and optional footer.
    #[must_use]
    pub fn render(&self, contents: Vec<Html>, footer: Option<Html>) -> Html {
        let mut view = node("Stack", self.name.clone(), self.classes);
        if let Some(title) = &self.title {
            view.attributes.push(("a11y_label".into(), title.clone()));
            view.children.push(label(title.clone()));
        }
        view.children.extend(contents);
        view.children.extend(footer);
        view
    }
}

/// The orientation of a separator.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SeparatorAxis {
    /// Separate items above and below the line.
    Horizontal,
    /// Separate items on opposite sides of the line.
    Vertical,
}

/// A separator with an optional readable label and no activation.
#[derive(Clone, Debug)]
pub struct Separator {
    name: Cow<'static, str>,
    axis: SeparatorAxis,
    dashed: bool,
}

impl Separator {
    /// Set the stable name, direction and line style.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, axis: SeparatorAxis, dashed: bool) -> Self {
        Self {
            name: name.into(),
            axis,
            dashed,
        }
    }

    /// Render a decorative or labelled separator.
    #[must_use]
    pub fn render(&self, title: Option<HtmlText>) -> Html {
        let (direction, classes) = match (self.axis, self.dashed) {
            (SeparatorAxis::Horizontal, false) => (
                "horizontal",
                "separator separator-horizontal separator-solid",
            ),
            (SeparatorAxis::Horizontal, true) => (
                "horizontal",
                "separator separator-horizontal separator-dashed",
            ),
            (SeparatorAxis::Vertical, false) => {
                ("vertical", "separator separator-vertical separator-solid")
            }
            (SeparatorAxis::Vertical, true) => {
                ("vertical", "separator separator-vertical separator-dashed")
            }
        };
        let mut view = node("Stack", self.name.clone(), classes);
        axis(&mut view, direction);
        view.children.extend(title.map(label));
        view
    }
}

/// A status bar with logical start, center, and end slots.
#[derive(Clone, Debug)]
pub struct StatusBar(Cow<'static, str>);

impl StatusBar {
    /// Set the name of the status area.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>) -> Self {
        Self(name.into())
    }

    /// Render the provided slots in logical order.
    #[must_use]
    pub fn render(&self, start: Option<Html>, center: Option<Html>, end: Option<Html>) -> Html {
        let classes = match (start.is_some(), end.is_some()) {
            (true, true) => "status-bar status-bar-both-ends",
            (true, false) => "status-bar status-bar-start",
            (false, true) => "status-bar status-bar-end",
            (false, false) => "status-bar status-bar-center",
        };
        let mut view = node("Stack", self.0.clone(), classes);
        axis(&mut view, "horizontal");
        view.children
            .extend(start.into_iter().chain(center).chain(end));
        view
    }
}

/// A sequence of named tiles with a caller-controlled column count.
#[derive(Clone, Debug)]
pub struct GridLayout {
    name: Cow<'static, str>,
    columns: NonZeroUsize,
}

impl GridLayout {
    /// Set the layout name and number of columns.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, columns: NonZeroUsize) -> Self {
        Self {
            name: name.into(),
            columns,
        }
    }

    /// Reflow the same tiles in reading order.
    #[must_use]
    pub fn render(&self, tiles: Vec<Html>) -> Html {
        let mut view = node("Stack", self.name.clone(), "grid-layout");
        if self.columns == NonZeroUsize::MIN {
            view.children = tiles;
        } else {
            for items in tiles.chunks(self.columns.get()) {
                let mut row =
                    Html::view_element("Stack", vec![("axis".into(), "horizontal".into())], false);
                row.children.extend_from_slice(items);
                view.children.push(row);
            }
        }
        view
    }
}

/// The size of a pane between inclusive bounds.
#[derive(Clone, Debug)]
pub struct Resizable {
    name: Cow<'static, str>,
    pane_name: Cow<'static, str>,
    bounds: RangeInclusive<u32>,
    size: u32,
}

impl Resizable {
    /// Set the group and pane names. Return no group for invalid bounds.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        pane_name: impl Into<Cow<'static, str>>,
        bounds: RangeInclusive<u32>,
        requested: u32,
    ) -> Option<Self> {
        if bounds.is_empty() {
            return None;
        }
        let size = requested.clamp(*bounds.start(), *bounds.end());
        Some(Self {
            name: name.into(),
            pane_name: pane_name.into(),
            bounds,
            size,
        })
    }

    /// Apply a requested size and report a change within the bounds.
    pub fn resize(&mut self, requested: u32) -> bool {
        let size = requested.clamp(*self.bounds.start(), *self.bounds.end());
        let changed = self.size != size;
        self.size = size;
        changed
    }

    /// Render the bounded pane and its neighboring content.
    #[must_use]
    pub fn render(&self, pane: Html, neighbor: Html, vertical: bool) -> Html {
        let mut first = node("Stack", self.pane_name.clone(), "resizable-pane");
        let (direction, dimension) = if vertical {
            ("vertical", "height")
        } else {
            ("horizontal", "width")
        };
        first
            .attributes
            .push((dimension.into(), self.size.to_string().into()));
        first.children.push(pane);
        let mut view = node("Stack", self.name.clone(), "resizable");
        axis(&mut view, direction);
        view.children.extend([first, neighbor]);
        view
    }
}

/// Introductory content with a stable page and scroll target.
#[derive(Clone, Debug)]
pub struct Welcome {
    name: Cow<'static, str>,
    scroll_name: Cow<'static, str>,
}

impl Welcome {
    /// Set the document and scroll region names.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        scroll_name: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            scroll_name: scroll_name.into(),
        }
    }

    /// Render the introduction in the named scroll region.
    #[must_use]
    pub fn render(&self, introduction: Html) -> Html {
        let mut scroll = node("Scroll", self.scroll_name.clone(), "");
        scroll.children.push(introduction);
        let mut page = node("Stack", self.name.clone(), "welcome");
        page.children.push(scroll);
        page
    }
}

/// One logical tab that can move between the strip and the overflow list.
#[derive(Clone, Debug)]
pub struct NavigationTab {
    key: Cow<'static, str>,
    control: Tab,
    enabled: bool,
}

impl NavigationTab {
    /// Associate the stable selection key with a tab control.
    #[must_use]
    pub fn new(key: impl Into<Cow<'static, str>>, control: Tab) -> Self {
        Self {
            key: key.into(),
            control,
            enabled: true,
        }
    }

    /// Set whether this item can request selection.
    #[must_use]
    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    fn render(&self, selected: &str) -> Html {
        self.control
            .render_enabled(self.key.clone(), self.key == selected, self.enabled)
    }
}

/// A named tab strip whose overflow preserves keys and selection.
#[derive(Clone, Debug)]
pub struct Tabs {
    name: Cow<'static, str>,
    selected: Cow<'static, str>,
}

impl Tabs {
    /// Set the tab list name and initially selected key.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, selected: impl Into<Cow<'static, str>>) -> Self {
        Self {
            name: name.into(),
            selected: selected.into(),
        }
    }

    /// Select an available tab and report whether it changed.
    pub fn select(&mut self, tabs: &[NavigationTab], requested: &str) -> bool {
        if self.selected == requested {
            return false;
        }
        let Some(tab) = tabs.iter().find(|tab| tab.key == requested && tab.enabled) else {
            return false;
        };
        self.selected = tab.key.clone();
        true
    }

    /// Return the stable key of the selected tab.
    #[must_use]
    pub fn selected(&self) -> &str {
        &self.selected
    }

    /// Render the strip up to the visible limit and render optional overflow controls.
    #[must_use]
    pub fn render(
        &self,
        tabs: &[NavigationTab],
        visible_limit: usize,
        overflow: Option<(&Button, bool)>,
    ) -> Html {
        let (visible, remaining) = tabs.split_at(visible_limit.min(tabs.len()));
        let mut strip = Html::view_element(
            "SegmentedControl",
            vec![("axis".into(), "horizontal".into())],
            false,
        );
        strip
            .children
            .extend(visible.iter().map(|tab| tab.render(&self.selected)));
        let mut view = node("Stack", self.name.clone(), "tabs");
        view.children.push(strip);
        if !remaining.is_empty() {
            if let Some((trigger, open)) = overflow {
                view.children
                    .push(trigger.clone().with_selected(open).render(true));
                if open {
                    let mut overflow = Html::view_element(
                        "Stack",
                        vec![("class".into(), "tabs-overflow".into())],
                        false,
                    );
                    overflow
                        .children
                        .extend(remaining.iter().map(|tab| tab.render(&self.selected)));
                    view.children.push(overflow);
                }
            }
        }
        view
    }
}

/// A workspace shell with one active panel below its navigation.
#[derive(Clone, Debug)]
pub struct Shell(Cow<'static, str>);

impl Shell {
    /// Set the workspace root name.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>) -> Self {
        Self(name.into())
    }

    /// Render the selected panel once and omit the inactive panels.
    #[must_use]
    pub fn render(&self, tabs: &Tabs, choices: &[NavigationTab], panels: &[(&str, Html)]) -> Html {
        let mut view = node("Stack", self.0.clone(), "shell");
        view.children
            .push(tabs.render(choices, choices.len(), None));
        if let Some((_, panel)) = panels.iter().find(|(key, _)| *key == tabs.selected()) {
            view.children.push(panel.clone());
        }
        view
    }
}

/// How a sidebar presents a collapsed group.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SidebarMode {
    /// Keep its named routes in a compact strip.
    Compact,
    /// Hide its routes until the user opens it again.
    Offcanvas,
    /// Keep it open regardless of the collapse request.
    Fixed,
}

/// A named sidebar with a reachable trigger and persistent route keys.
#[derive(Clone, Debug)]
pub struct Sidebar {
    name: Cow<'static, str>,
    toggle: Button,
    mode: SidebarMode,
}

impl Sidebar {
    /// Set the sidebar name, collapse behavior and trigger.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, mode: SidebarMode, toggle: Button) -> Self {
        Self {
            name: name.into(),
            toggle,
            mode,
        }
    }

    /// Render the routes that remain available in the current mode.
    #[must_use]
    pub fn render(&self, collapsed: bool, selected: &str, routes: &[NavigationTab]) -> Html {
        let classes = if collapsed && self.mode == SidebarMode::Compact {
            "sidebar sidebar-compact"
        } else {
            "sidebar"
        };
        let mut view = node("Stack", self.name.clone(), classes);
        if self.mode != SidebarMode::Fixed {
            view.children
                .push(self.toggle.clone().with_selected(!collapsed).render(true));
        }
        if !collapsed || self.mode != SidebarMode::Offcanvas {
            view.children
                .extend(routes.iter().map(|route| route.render(selected)));
        }
        view
    }
}

/// A dock region whose selected panel stays assigned while the region is closed.
#[derive(Clone, Debug)]
pub struct DockRegion {
    name: Cow<'static, str>,
    open: bool,
    tabs: Tabs,
    toggle: Button,
}

impl DockRegion {
    /// Set the region name, selected tab and named visibility action.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, tabs: Tabs, toggle: Button) -> Self {
        Self {
            name: name.into(),
            open: true,
            tabs,
            toggle,
        }
    }

    /// Set region visibility without replacing its selected tab.
    pub fn set_open(&mut self, open: bool) {
        self.open = open;
    }

    /// Render the visibility action and any open panel.
    #[must_use]
    pub fn render(&self, choices: &[NavigationTab], panels: &[(&str, Html)]) -> Html {
        let mut view = node("Stack", self.name.clone(), "dock-region");
        view.children
            .push(self.toggle.clone().with_selected(self.open).render(true));
        if self.open {
            view.children
                .push(self.tabs.render(choices, choices.len(), None));
            if let Some((_, panel)) = panels.iter().find(|(key, _)| *key == self.tabs.selected()) {
                view.children.push(panel.clone());
            }
        }
        view
    }
}

/// A scroll region that follows keyboard focus through a long form.
#[derive(Clone, Debug)]
pub struct RevealTabFocus(Cow<'static, str>);

impl RevealTabFocus {
    /// Set the scroll region name.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>) -> Self {
        Self(name.into())
    }

    /// Preserve the order and names of the renderable fields.
    #[must_use]
    pub fn render(&self, fields: Vec<Html>) -> Html {
        let mut view = node("Scroll", self.0.clone(), REVEAL_TAB_FOCUS_CLASS);
        view.children = fields;
        view
    }
}
