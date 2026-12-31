//! Headless, themeable layout primitives for `Shell` workspaces.

use alloc::{
    borrow::{Cow, ToOwned},
    format, vec,
    vec::Vec,
};

use foundation_ui_traits::{Html, HtmlText};

use super::Shell;

/// Layout mode for a responsive master-detail shell.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ShellLayoutMode {
    /// Show a horizontal split pane on wide desktop and browser hosts.
    #[default]
    SplitPane,
    /// Show a native list surface that owns its own scrolling.
    MobileList,
    /// Show a vertical stack wrapped in a scroll container.
    MobileStack,
}

impl ShellLayoutMode {
    /// Select a shell layout mode from desktop and native-list capabilities.
    #[must_use]
    pub const fn for_surface(desktop: bool, native_list: bool) -> Self {
        if desktop {
            Self::SplitPane
        } else if native_list {
            Self::MobileList
        } else {
            Self::MobileStack
        }
    }

    /// Return true when the shell uses a desktop split-pane layout.
    #[must_use]
    pub const fn is_split_pane(self) -> bool {
        matches!(self, Self::SplitPane)
    }

    /// Return the matching card-list presentation for this layout mode.
    #[must_use]
    pub const fn card_list_presentation(self) -> CardListPresentation {
        match self {
            Self::MobileList => CardListPresentation::NativeList,
            Self::SplitPane | Self::MobileStack => CardListPresentation::Stack,
        }
    }
}

/// Container presentation for a responsive card list.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CardListPresentation {
    /// Render cards inside a vertical `Stack` container.
    #[default]
    Stack,
    /// Render cards inside a native `List` container.
    NativeList,
}

impl CardListPresentation {
    /// Select `NativeList` when the host prefers a native list container.
    #[must_use]
    pub const fn for_native_list(use_native_list: bool) -> Self {
        if use_native_list {
            Self::NativeList
        } else {
            Self::Stack
        }
    }
}

/// A responsive card list that renders as a native `List` or a `Stack`.
#[derive(Clone, Debug)]
pub struct NativeCardList {
    id: Cow<'static, str>,
    presentation: CardListPresentation,
    list_class: Cow<'static, str>,
    stack_class: Cow<'static, str>,
    align: Option<Cow<'static, str>>,
    list_spacing: Option<Cow<'static, str>>,
    stack_spacing: Option<Cow<'static, str>>,
}

impl NativeCardList {
    /// Create a card list with a stable identifier and presentation mode.
    #[must_use]
    pub fn new(id: impl Into<Cow<'static, str>>, presentation: CardListPresentation) -> Self {
        Self {
            id: id.into(),
            presentation,
            list_class: Cow::Borrowed(""),
            stack_class: Cow::Borrowed(""),
            align: Some(Cow::Borrowed("start")),
            list_spacing: Some(Cow::Borrowed("12")),
            stack_spacing: Some(Cow::Borrowed("22")),
        }
    }

    /// Set the utility classes applied when rendering a native `List`.
    #[must_use]
    pub fn with_list_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.list_class = class.into();
        self
    }

    /// Set the utility classes applied when rendering a `Stack`.
    #[must_use]
    pub fn with_stack_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.stack_class = class.into();
        self
    }

    /// Set the cross-axis alignment attribute on the container.
    #[must_use]
    pub fn with_align(mut self, align: impl Into<Cow<'static, str>>) -> Self {
        let align = align.into();
        self.align = (!align.is_empty()).then_some(align);
        self
    }

    /// Set the item spacing applied when rendering a native `List`.
    #[must_use]
    pub fn with_list_spacing(mut self, spacing: impl Into<Cow<'static, str>>) -> Self {
        let spacing = spacing.into();
        self.list_spacing = (!spacing.is_empty()).then_some(spacing);
        self
    }

    /// Set the item spacing applied when rendering a `Stack`.
    #[must_use]
    pub fn with_stack_spacing(mut self, spacing: impl Into<Cow<'static, str>>) -> Self {
        let spacing = spacing.into();
        self.stack_spacing = (!spacing.is_empty()).then_some(spacing);
        self
    }

    /// Return the active container presentation.
    #[must_use]
    pub const fn presentation(&self) -> CardListPresentation {
        self.presentation
    }

    /// Render the items and optional empty-state node inside the chosen container.
    #[must_use]
    pub fn render(&self, items: Vec<Html>, empty: Option<Html>) -> Html {
        let (tag, classes, spacing) = match self.presentation {
            CardListPresentation::NativeList => (
                "List",
                self.list_class.as_ref(),
                self.list_spacing.as_deref(),
            ),
            CardListPresentation::Stack => (
                "Stack",
                self.stack_class.as_ref(),
                self.stack_spacing.as_deref(),
            ),
        };
        let mut attributes = vec![("id".into(), self.id.clone().into())];
        if !classes.is_empty() {
            attributes.push(("class".into(), classes.to_owned().into()));
        }
        if let Some(align) = &self.align {
            attributes.push(("align".into(), align.clone().into()));
        }
        if let Some(spacing) = spacing {
            attributes.push(("spacing".into(), spacing.to_owned().into()));
        }
        let mut view = Html::view_element(tag, attributes, false);
        view.children = items;
        if let Some(empty) = empty {
            view.children.push(empty);
        }
        view
    }
}

/// A horizontal split view with a navigation sidebar, optional divider, and main pane.
#[derive(Clone, Debug)]
pub struct SplitView {
    id: Cow<'static, str>,
    class: Cow<'static, str>,
    side_id: Cow<'static, str>,
    side_class: Cow<'static, str>,
    side_spacing: Cow<'static, str>,
    side_a11y_label: Option<HtmlText>,
    navigation_class: Cow<'static, str>,
    divider_id: Option<Cow<'static, str>>,
    divider_class: Cow<'static, str>,
}

impl SplitView {
    /// Create a split view with root and sidebar identifiers.
    #[must_use]
    pub fn new(id: impl Into<Cow<'static, str>>, side_id: impl Into<Cow<'static, str>>) -> Self {
        Self {
            id: id.into(),
            class: Cow::Borrowed(""),
            side_id: side_id.into(),
            side_class: Cow::Borrowed(""),
            side_spacing: Cow::Borrowed("0"),
            side_a11y_label: None,
            navigation_class: Cow::Borrowed(""),
            divider_id: None,
            divider_class: Cow::Borrowed(""),
        }
    }

    /// Set the utility classes on the split-view root.
    #[must_use]
    pub fn with_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.class = class.into();
        self
    }

    /// Set the utility classes on the sidebar container.
    #[must_use]
    pub fn with_side_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.side_class = class.into();
        self
    }

    /// Set the spacing between the sidebar navigation pane and divider.
    #[must_use]
    pub fn with_side_spacing(mut self, spacing: impl Into<Cow<'static, str>>) -> Self {
        self.side_spacing = spacing.into();
        self
    }

    /// Set the accessibility label on the sidebar container.
    #[must_use]
    pub fn with_side_a11y_label(mut self, label: impl Into<HtmlText>) -> Self {
        self.side_a11y_label = Some(label.into());
        self
    }

    /// Set the utility classes on the inner navigation wrapper inside the sidebar.
    #[must_use]
    pub fn with_navigation_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.navigation_class = class.into();
        self
    }

    /// Add a named divider between the sidebar and the main pane.
    #[must_use]
    pub fn with_divider(
        mut self,
        id: impl Into<Cow<'static, str>>,
        class: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.divider_id = Some(id.into());
        self.divider_class = class.into();
        self
    }

    /// Render the horizontal split-view root with its sidebar and main content.
    #[must_use]
    pub fn render(&self, sidebar: Html, main: Html) -> Html {
        let mut nav_attrs = Vec::new();
        if !self.navigation_class.is_empty() {
            nav_attrs.push(("class".into(), self.navigation_class.clone().into()));
        }
        let mut navigation = Html::view_element("Stack", nav_attrs, false);
        navigation.children.push(sidebar);

        let mut side_attrs = vec![("id".into(), self.side_id.clone().into())];
        if !self.side_class.is_empty() {
            side_attrs.push(("class".into(), self.side_class.clone().into()));
        }
        side_attrs.push(("axis".into(), "horizontal".into()));
        if !self.side_spacing.is_empty() {
            side_attrs.push(("spacing".into(), self.side_spacing.clone().into()));
        }
        if let Some(label) = &self.side_a11y_label {
            side_attrs.push(("a11y_label".into(), label.clone()));
        }
        let mut side = Html::view_element("Stack", side_attrs, false);
        side.children.push(navigation);

        if let Some(divider_id) = &self.divider_id {
            let mut divider_attrs = vec![("id".into(), divider_id.clone().into())];
            if !self.divider_class.is_empty() {
                divider_attrs.push(("class".into(), self.divider_class.clone().into()));
            }
            side.children
                .push(Html::view_element("Stack", divider_attrs, false));
        }

        let mut root_attrs = vec![("id".into(), self.id.clone().into())];
        if !self.class.is_empty() {
            root_attrs.push(("class".into(), self.class.clone().into()));
        }
        root_attrs.push(("axis".into(), "horizontal".into()));
        let mut root = Html::view_element("Stack", root_attrs, false);
        root.children.push(side);
        root.children.push(main);
        root
    }
}

/// A responsive master-detail shell for desktop split panes and mobile stacks or lists.
#[derive(Clone, Debug)]
pub struct MasterDetailShell {
    layout_id: Cow<'static, str>,
    layout_class: Cow<'static, str>,
    master_id: Cow<'static, str>,
    desktop_master_class: Cow<'static, str>,
    mobile_master_class: Cow<'static, str>,
    rail_wrapper_class: Cow<'static, str>,
    main_wrapper_class: Cow<'static, str>,
    scroll_id: Cow<'static, str>,
    scroll_class: Cow<'static, str>,
    controls_id: Cow<'static, str>,
    controls_class: Cow<'static, str>,
    controls_spacing: Cow<'static, str>,
    detail_region_id: Cow<'static, str>,
    desktop_detail_region_class: Cow<'static, str>,
    mode: ShellLayoutMode,
}

impl MasterDetailShell {
    /// Create a master-detail shell with stable region identifiers and a layout mode.
    #[must_use]
    pub fn new(
        layout_id: impl Into<Cow<'static, str>>,
        master_id: impl Into<Cow<'static, str>>,
        detail_region_id: impl Into<Cow<'static, str>>,
        mode: ShellLayoutMode,
    ) -> Self {
        Self {
            layout_id: layout_id.into(),
            layout_class: Cow::Borrowed(""),
            master_id: master_id.into(),
            desktop_master_class: Cow::Borrowed(""),
            mobile_master_class: Cow::Borrowed(""),
            rail_wrapper_class: Cow::Borrowed(""),
            main_wrapper_class: Cow::Borrowed(""),
            scroll_id: Cow::Borrowed(""),
            scroll_class: Cow::Borrowed(""),
            controls_id: Cow::Borrowed(""),
            controls_class: Cow::Borrowed(""),
            controls_spacing: Cow::Borrowed("16"),
            detail_region_id: detail_region_id.into(),
            desktop_detail_region_class: Cow::Borrowed(""),
            mode,
        }
    }

    /// Return the active responsive layout mode.
    #[must_use]
    pub const fn mode(&self) -> ShellLayoutMode {
        self.mode
    }

    /// Set the utility classes on the outer shell layout container.
    #[must_use]
    pub fn with_layout_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.layout_class = class.into();
        self
    }

    /// Set the desktop and mobile utility classes on the master container.
    #[must_use]
    pub fn with_master_classes(
        mut self,
        desktop_class: impl Into<Cow<'static, str>>,
        mobile_class: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.desktop_master_class = desktop_class.into();
        self.mobile_master_class = mobile_class.into();
        self
    }

    /// Set the utility classes on the desktop navigation rail wrapper.
    #[must_use]
    pub fn with_rail_wrapper_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.rail_wrapper_class = class.into();
        self
    }

    /// Set the utility classes on the desktop main results wrapper.
    #[must_use]
    pub fn with_main_wrapper_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.main_wrapper_class = class.into();
        self
    }

    /// Set the identifier and classes for the scrollable results container.
    #[must_use]
    pub fn with_results_scroll(
        mut self,
        id: impl Into<Cow<'static, str>>,
        class: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.scroll_id = id.into();
        self.scroll_class = class.into();
        self
    }

    /// Set the identifier, classes, and spacing for the mobile controls bar.
    #[must_use]
    pub fn with_mobile_controls(
        mut self,
        id: impl Into<Cow<'static, str>>,
        class: impl Into<Cow<'static, str>>,
        spacing: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.controls_id = id.into();
        self.controls_class = class.into();
        self.controls_spacing = spacing.into();
        self
    }

    /// Set the utility classes on the detail region when a desktop detail pane is open.
    #[must_use]
    pub fn with_desktop_detail_region_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.desktop_detail_region_class = class.into();
        self
    }

    /// Render an empty master node with updated visibility attributes for incremental refreshes.
    #[must_use]
    pub fn render_master_visibility(&self, detail_open: bool) -> Html {
        let hidden = if detail_open { "true" } else { "false" };
        if self.mode.is_split_pane() {
            let mut attrs = vec![("id".into(), self.master_id.clone().into())];
            if !self.desktop_master_class.is_empty() {
                attrs.push(("class".into(), self.desktop_master_class.clone().into()));
            }
            attrs.push(("axis".into(), "horizontal".into()));
            attrs.push(("hidden".into(), hidden.into()));
            Html::view_element("Stack", attrs, false)
        } else {
            let mut attrs = vec![("id".into(), self.master_id.clone().into())];
            if !self.mobile_master_class.is_empty() {
                attrs.push(("class".into(), self.mobile_master_class.clone().into()));
            }
            attrs.push(("hidden".into(), hidden.into()));
            attrs.push(("align".into(), "start".into()));
            Html::view_element("Stack", attrs, false)
        }
    }

    /// Render the detail region container around an optional detail view.
    #[must_use]
    pub fn render_detail_region(&self, detail: Option<Html>) -> Html {
        let class = if self.mode.is_split_pane() && detail.is_some() {
            self.desktop_detail_region_class.as_ref()
        } else {
            ""
        };
        let mut region = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.detail_region_id.clone().into()),
                ("class".into(), class.to_owned().into()),
            ],
            false,
        );
        if let Some(detail) = detail {
            region.children.push(detail);
        }
        region
    }

    /// Render the master-detail shell using a pre-rendered detail region node.
    #[must_use]
    pub fn render_with_detail_region(
        &self,
        detail_open: bool,
        rail: Option<Html>,
        mobile_controls: Vec<Html>,
        results: Html,
        detail_region: Html,
    ) -> Html {
        if self.mode.is_split_pane() {
            if let Some(rail) = rail {
                let mut rail_attrs = Vec::new();
                if !self.rail_wrapper_class.is_empty() {
                    rail_attrs.push(("class".into(), self.rail_wrapper_class.clone().into()));
                }
                let mut rail_wrap = Html::view_element("Stack", rail_attrs, false);
                rail_wrap.children.push(rail);

                let scroll = self.wrap_scroll(results);
                let mut main_attrs = Vec::new();
                if !self.main_wrapper_class.is_empty() {
                    main_attrs.push(("class".into(), self.main_wrapper_class.clone().into()));
                }
                let mut main_wrap = Html::view_element("Stack", main_attrs, false);
                main_wrap.children.push(scroll);

                let mut master = self.render_master_visibility(detail_open);
                master.children.push(rail_wrap);
                master.children.push(main_wrap);

                let mut root_attrs = vec![("id".into(), self.layout_id.clone().into())];
                if !self.layout_class.is_empty() {
                    root_attrs.push(("class".into(), self.layout_class.clone().into()));
                }
                let mut root = Html::view_element("Stack", root_attrs, false);
                root.children.push(master);
                root.children.push(detail_region);
                return root;
            }
        }

        let results = if self.mode == ShellLayoutMode::MobileList {
            results
        } else {
            self.wrap_scroll(results)
        };

        let mut controls_attrs = Vec::new();
        if !self.controls_id.is_empty() {
            controls_attrs.push(("id".into(), self.controls_id.clone().into()));
        }
        if !self.controls_class.is_empty() {
            controls_attrs.push(("class".into(), self.controls_class.clone().into()));
        }
        controls_attrs.push(("axis".into(), "horizontal".into()));
        if !self.controls_spacing.is_empty() {
            controls_attrs.push(("spacing".into(), self.controls_spacing.clone().into()));
        }
        let mut controls = Html::view_element("Stack", controls_attrs, false);
        controls.children = mobile_controls;

        let mut master = self.render_master_visibility(detail_open);
        master.children.push(controls);
        master.children.push(results);

        let mut root_attrs = vec![("id".into(), self.layout_id.clone().into())];
        if !self.layout_class.is_empty() {
            root_attrs.push(("class".into(), self.layout_class.clone().into()));
        }
        root_attrs.push(("align".into(), "start".into()));
        let mut root = Html::view_element("Stack", root_attrs, false);
        root.children.push(master);
        root.children.push(detail_region);
        root
    }

    /// Render the master-detail shell and wrap an optional detail view in the detail region.
    #[must_use]
    pub fn render(
        &self,
        detail_open: bool,
        rail: Option<Html>,
        mobile_controls: Vec<Html>,
        results: Html,
        detail: Option<Html>,
    ) -> Html {
        let detail_region = self.render_detail_region(detail);
        self.render_with_detail_region(detail_open, rail, mobile_controls, results, detail_region)
    }

    fn wrap_scroll(&self, child: Html) -> Html {
        let mut attrs = Vec::new();
        if !self.scroll_id.is_empty() {
            attrs.push(("id".into(), self.scroll_id.clone().into()));
        }
        if !self.scroll_class.is_empty() {
            attrs.push(("class".into(), self.scroll_class.clone().into()));
        }
        let mut scroll = Html::view_element("Scroll", attrs, false);
        scroll.children.push(child);
        scroll
    }
}

/// Typed presentation defaults for native detail-view controls.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NativeDetailStyle {
    field_class: Cow<'static, str>,
    compact_field_class: Cow<'static, str>,
    textarea_class: Cow<'static, str>,
    primary_action_class: Cow<'static, str>,
    action_class: Cow<'static, str>,
    flow_class: Cow<'static, str>,
    compact_field_ids: Vec<Cow<'static, str>>,
    form_flow: bool,
}

impl Default for NativeDetailStyle {
    fn default() -> Self {
        Self::new()
    }
}

impl NativeDetailStyle {
    /// Create native detail control defaults using the built-in theme classes.
    #[must_use]
    pub fn new() -> Self {
        Self {
            field_class: Cow::Borrowed("explorer-detail-field"),
            compact_field_class: Cow::Borrowed("explorer-detail-field-compact"),
            textarea_class: Cow::Borrowed("explorer-detail-textarea explorer-detail-field"),
            primary_action_class: Cow::Borrowed("explorer-detail-primary"),
            action_class: Cow::Borrowed("explorer-detail-action"),
            flow_class: Cow::Borrowed("explorer-detail-flow"),
            compact_field_ids: Vec::new(),
            form_flow: false,
        }
    }

    /// Enable or disable flow-spacing classes on `Stack` containers.
    #[must_use]
    pub const fn with_form_flow(mut self, form_flow: bool) -> Self {
        self.form_flow = form_flow;
        self
    }

    /// Mark an input identifier to receive the compact field class.
    #[must_use]
    pub fn with_compact_field_id(mut self, id: impl Into<Cow<'static, str>>) -> Self {
        self.compact_field_ids.push(id.into());
        self
    }

    /// Override the default class prepended to `TextInput` and `SearchInput` controls.
    #[must_use]
    pub fn with_field_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.field_class = class.into();
        self
    }

    /// Override the default class prepended to compact input controls.
    #[must_use]
    pub fn with_compact_field_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.compact_field_class = class.into();
        self
    }

    /// Override the default class prepended to `Textarea` controls.
    #[must_use]
    pub fn with_textarea_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.textarea_class = class.into();
        self
    }

    /// Override the default class prepended to `SubmitButton` controls.
    #[must_use]
    pub fn with_primary_action_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.primary_action_class = class.into();
        self
    }

    /// Override the default class prepended to `Button` and `CancelButton` controls.
    #[must_use]
    pub fn with_action_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.action_class = class.into();
        self
    }

    /// Override the default class prepended to `Stack` containers when `form_flow` is true.
    #[must_use]
    pub fn with_flow_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.flow_class = class.into();
        self
    }

    /// Prepend a class to a view so explicit control classes still take precedence.
    pub fn prepend_class(view: &mut Html, class: &str) {
        if class.is_empty() {
            return;
        }
        if let Some((_, current)) = view
            .attributes
            .iter_mut()
            .find(|(name, _)| name.name() == Some("class"))
        {
            *current = format!("{class} {current}").into();
        } else {
            view.attributes
                .push(("class".into(), class.to_owned().into()));
        }
    }

    /// Apply the configured native detail presentation classes to a rendered view tree.
    pub fn apply(&self, view: &mut Html) {
        let tag = view.tag.as_ref().and_then(|tag| tag.name());
        let class = match tag {
            Some("TextInput" | "SearchInput") => {
                let compact = view.attributes.iter().any(|(name, value)| {
                    name.name() == Some("id")
                        && self
                            .compact_field_ids
                            .iter()
                            .any(|id| id.as_ref() == value.as_ref())
                });
                if compact {
                    Some(self.compact_field_class.as_ref())
                } else {
                    Some(self.field_class.as_ref())
                }
            }
            Some("Textarea") => Some(self.textarea_class.as_ref()),
            Some("SubmitButton") => Some(self.primary_action_class.as_ref()),
            Some("Button" | "CancelButton") => Some(self.action_class.as_ref()),
            Some("Stack") if self.form_flow => Some(self.flow_class.as_ref()),
            _ => None,
        };
        if let Some(class) = class {
            Self::prepend_class(view, class);
        }
        for child in &mut view.children {
            self.apply(child);
        }
    }
}

impl Shell {
    /// Render a vertical shell container with caller-provided utility classes.
    #[must_use]
    pub fn container(
        name: impl Into<HtmlText>,
        classes: impl Into<HtmlText>,
        children: Vec<Html>,
    ) -> Html {
        let classes = classes.into();
        let mut attributes = vec![("id".into(), name.into())];
        if !classes.is_empty() {
            attributes.push(("class".into(), classes));
        }
        let mut stack = Html::view_element("Stack", attributes, false);
        stack.children = children;
        stack
    }

    /// Render a horizontal shell row with caller-provided utility classes.
    #[must_use]
    pub fn row(
        name: impl Into<HtmlText>,
        classes: impl Into<HtmlText>,
        children: Vec<Html>,
    ) -> Html {
        let classes = classes.into();
        let mut attributes = vec![
            ("id".into(), name.into()),
            ("axis".into(), "horizontal".into()),
        ];
        if !classes.is_empty() {
            attributes.push(("class".into(), classes));
        }
        let mut stack = Html::view_element("Stack", attributes, false);
        stack.children = children;
        stack
    }

    /// Render a shell section with a header node and body nodes.
    #[must_use]
    pub fn section(
        name: impl Into<HtmlText>,
        classes: impl Into<HtmlText>,
        header: Html,
        body: Vec<Html>,
    ) -> Html {
        let mut children = Vec::with_capacity(body.len() + 1);
        children.push(header);
        children.extend(body);
        Self::container(name, classes, children)
    }

    /// Render a shell pane with a header node and content node.
    #[must_use]
    pub fn pane(
        name: impl Into<HtmlText>,
        classes: impl Into<HtmlText>,
        header: Html,
        content: Html,
    ) -> Html {
        Self::container(name, classes, vec![header, content])
    }

    /// Render a shell workspace root with caller-provided utility classes and children.
    #[must_use]
    pub fn workspace(&self, classes: impl Into<Cow<'static, str>>, children: Vec<Html>) -> Html {
        let classes = classes.into();
        let full_class = if classes.is_empty() {
            Cow::Borrowed("shell")
        } else {
            Cow::Owned(format!("shell {classes}"))
        };
        Self::container(self.0.clone(), full_class, children)
    }
}
