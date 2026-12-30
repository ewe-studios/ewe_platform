//! Headless, themeable layout primitives for `Settings` pages.

use alloc::{borrow::Cow, format, vec, vec::Vec};

use foundation_ui_traits::{Html, HtmlText};

fn text_node(id: HtmlText, classes: Option<&Cow<'static, str>>, content: HtmlText) -> Html {
    let mut attributes = vec![("id".into(), id)];
    if let Some(classes) = classes.filter(|value| !value.is_empty()) {
        attributes.push(("class".into(), classes.clone().into()));
    }
    let mut node = Html::view_element("Text", attributes, false);
    let mut value = Html::new();
    value.text = Some(content);
    node.children.push(value);
    node
}

fn stack_node(
    id: Option<HtmlText>,
    axis: Option<&'static str>,
    align: Option<&'static str>,
    spacing: Option<&Cow<'static, str>>,
    classes: Option<&Cow<'static, str>>,
    children: Vec<Html>,
) -> Html {
    let mut attributes = Vec::new();
    if let Some(id) = id {
        attributes.push(("id".into(), id));
    }
    if let Some(axis) = axis {
        attributes.push(("axis".into(), axis.into()));
    }
    if let Some(align) = align {
        attributes.push(("align".into(), align.into()));
    }
    if let Some(spacing) = spacing.filter(|value| !value.is_empty()) {
        attributes.push(("spacing".into(), spacing.clone().into()));
    }
    if let Some(classes) = classes.filter(|value| !value.is_empty()) {
        attributes.push(("class".into(), classes.clone().into()));
    }
    let mut stack = Html::view_element("Stack", attributes, false);
    stack.children = children;
    stack
}

/// Layout direction for a `SettingsItem` row.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SettingsItemLayout {
    /// Place the title and description beside the trailing control.
    #[default]
    Horizontal,
    /// Stack the title, description, and control vertically.
    Vertical,
}

/// Headless shell for a settings page with toolbar, sidebar, and content slots.
#[derive(Clone, Debug)]
pub struct SettingsPage {
    id: Cow<'static, str>,
    body_id: Option<Cow<'static, str>>,
    content_id: Option<Cow<'static, str>>,
    toolbar: Option<Html>,
    sidebar: Option<Html>,
    divider: Option<Html>,
    utility_classes: Option<Cow<'static, str>>,
    body_classes: Option<Cow<'static, str>>,
    sidebar_classes: Option<Cow<'static, str>>,
    content_classes: Option<Cow<'static, str>>,
    spacing: Cow<'static, str>,
    body_spacing: Cow<'static, str>,
    sidebar_spacing: Cow<'static, str>,
    content_spacing: Cow<'static, str>,
}

impl SettingsPage {
    /// Create a settings page shell with the given root identifier.
    #[must_use]
    pub fn new(id: impl Into<Cow<'static, str>>) -> Self {
        Self {
            id: id.into(),
            body_id: None,
            content_id: None,
            toolbar: None,
            sidebar: None,
            divider: None,
            utility_classes: None,
            body_classes: None,
            sidebar_classes: None,
            content_classes: None,
            spacing: Cow::Borrowed("0"),
            body_spacing: Cow::Borrowed("0"),
            sidebar_spacing: Cow::Borrowed("0"),
            content_spacing: Cow::Borrowed("14"),
        }
    }

    /// Override the identifier of the horizontal body container.
    #[must_use]
    pub fn with_body_id(mut self, id: impl Into<Cow<'static, str>>) -> Self {
        self.body_id = Some(id.into());
        self
    }

    /// Override the identifier of the content pane container.
    #[must_use]
    pub fn with_content_id(mut self, id: impl Into<Cow<'static, str>>) -> Self {
        self.content_id = Some(id.into());
        self
    }

    /// Place an optional toolbar node above the settings body.
    #[must_use]
    pub fn with_toolbar(mut self, toolbar: Html) -> Self {
        self.toolbar = Some(toolbar);
        self
    }

    /// Place a sidebar node at the start of the settings body.
    #[must_use]
    pub fn with_sidebar(mut self, sidebar: Html) -> Self {
        self.sidebar = Some(sidebar);
        self
    }

    /// Place an optional divider node between the sidebar and the content pane.
    #[must_use]
    pub fn with_divider(mut self, divider: Html) -> Self {
        self.divider = Some(divider);
        self
    }

    /// Set caller-owned utility classes on the root page container.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Set caller-owned utility classes on the horizontal body container.
    #[must_use]
    pub fn with_body_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.body_classes = Some(classes.into());
        self
    }

    /// Set caller-owned utility classes on the sidebar wrapper container.
    #[must_use]
    pub fn with_sidebar_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.sidebar_classes = Some(classes.into());
        self
    }

    /// Set caller-owned utility classes on the content pane container.
    #[must_use]
    pub fn with_content_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.content_classes = Some(classes.into());
        self
    }

    /// Set the spacing on the root page container.
    #[must_use]
    pub fn with_spacing(mut self, spacing: impl Into<Cow<'static, str>>) -> Self {
        self.spacing = spacing.into();
        self
    }

    /// Set the spacing on the horizontal body container.
    #[must_use]
    pub fn with_body_spacing(mut self, spacing: impl Into<Cow<'static, str>>) -> Self {
        self.body_spacing = spacing.into();
        self
    }

    /// Set the spacing on the sidebar wrapper container.
    #[must_use]
    pub fn with_sidebar_spacing(mut self, spacing: impl Into<Cow<'static, str>>) -> Self {
        self.sidebar_spacing = spacing.into();
        self
    }

    /// Set the spacing on the content pane container.
    #[must_use]
    pub fn with_content_spacing(mut self, spacing: impl Into<Cow<'static, str>>) -> Self {
        self.content_spacing = spacing.into();
        self
    }

    /// Render the settings page shell with the given content pane nodes.
    #[must_use]
    pub fn render(&self, content: Vec<Html>) -> Html {
        let body_id: HtmlText = match &self.body_id {
            Some(id) => id.clone().into(),
            None => format!("{}-body", self.id).into(),
        };
        let content_id: HtmlText = match &self.content_id {
            Some(id) => id.clone().into(),
            None => format!("{}-content", self.id).into(),
        };

        let mut body_children = Vec::new();
        if let Some(sidebar) = &self.sidebar {
            body_children.push(stack_node(
                None,
                None,
                None,
                Some(&self.sidebar_spacing),
                self.sidebar_classes.as_ref(),
                vec![sidebar.clone()],
            ));
        }
        if let Some(divider) = &self.divider {
            body_children.push(divider.clone());
        }
        body_children.push(stack_node(
            Some(content_id),
            None,
            None,
            Some(&self.content_spacing),
            self.content_classes.as_ref(),
            content,
        ));

        let body = stack_node(
            Some(body_id),
            Some("horizontal"),
            None,
            Some(&self.body_spacing),
            self.body_classes.as_ref(),
            body_children,
        );

        let mut root_children = Vec::with_capacity(2);
        if let Some(toolbar) = &self.toolbar {
            root_children.push(toolbar.clone());
        }
        root_children.push(body);

        stack_node(
            Some(self.id.clone().into()),
            None,
            None,
            Some(&self.spacing),
            self.utility_classes.as_ref(),
            root_children,
        )
    }
}

/// Headless navigation sidebar for a settings page.
#[derive(Clone, Debug)]
pub struct SettingsSidebar {
    id: Cow<'static, str>,
    list_id: Option<Cow<'static, str>>,
    header: Option<Html>,
    utility_classes: Option<Cow<'static, str>>,
    list_classes: Option<Cow<'static, str>>,
    spacing: Cow<'static, str>,
    list_spacing: Cow<'static, str>,
}

impl SettingsSidebar {
    /// Create a settings sidebar with the given container identifier.
    #[must_use]
    pub fn new(id: impl Into<Cow<'static, str>>) -> Self {
        Self {
            id: id.into(),
            list_id: None,
            header: None,
            utility_classes: None,
            list_classes: None,
            spacing: Cow::Borrowed("8"),
            list_spacing: Cow::Borrowed("2"),
        }
    }

    /// Override the identifier of the inner navigation list container.
    #[must_use]
    pub fn with_list_id(mut self, id: impl Into<Cow<'static, str>>) -> Self {
        self.list_id = Some(id.into());
        self
    }

    /// Place an optional header node such as a search field above the navigation list.
    #[must_use]
    pub fn with_header(mut self, header: Html) -> Self {
        self.header = Some(header);
        self
    }

    /// Set caller-owned utility classes on the outer sidebar container.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Set caller-owned utility classes on the inner navigation list container.
    #[must_use]
    pub fn with_list_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.list_classes = Some(classes.into());
        self
    }

    /// Set the spacing between the optional header and the navigation list.
    #[must_use]
    pub fn with_spacing(mut self, spacing: impl Into<Cow<'static, str>>) -> Self {
        self.spacing = spacing.into();
        self
    }

    /// Set the spacing between items inside the navigation list.
    #[must_use]
    pub fn with_list_spacing(mut self, spacing: impl Into<Cow<'static, str>>) -> Self {
        self.list_spacing = spacing.into();
        self
    }

    /// Build a group heading text node for use inside a `SettingsSidebar`.
    #[must_use]
    pub fn group_heading(
        id: impl Into<HtmlText>,
        label: impl Into<HtmlText>,
        classes: impl Into<Cow<'static, str>>,
    ) -> Html {
        let classes = classes.into();
        text_node(id.into(), Some(&classes), label.into())
    }

    /// Render the sidebar with its optional header and navigation item nodes.
    #[must_use]
    pub fn render(&self, items: Vec<Html>) -> Html {
        let list_id: HtmlText = match &self.list_id {
            Some(id) => id.clone().into(),
            None => format!("{}-list", self.id).into(),
        };
        let list = stack_node(
            Some(list_id),
            None,
            None,
            Some(&self.list_spacing),
            self.list_classes.as_ref(),
            items,
        );
        let mut children = Vec::with_capacity(2);
        if let Some(header) = &self.header {
            children.push(header.clone());
        }
        children.push(list);
        stack_node(
            Some(self.id.clone().into()),
            None,
            None,
            Some(&self.spacing),
            self.utility_classes.as_ref(),
            children,
        )
    }
}

/// Headless titled container for a group of related setting items.
#[derive(Clone, Debug)]
pub struct SettingsGroup {
    id: Cow<'static, str>,
    title: HtmlText,
    description: Option<HtmlText>,
    footer: Option<Html>,
    utility_classes: Option<Cow<'static, str>>,
    title_classes: Option<Cow<'static, str>>,
    description_classes: Option<Cow<'static, str>>,
    box_classes: Option<Cow<'static, str>>,
    spacing: Cow<'static, str>,
    items_spacing: Cow<'static, str>,
}

impl SettingsGroup {
    /// Create a settings group with an identifier and heading title.
    #[must_use]
    pub fn new(id: impl Into<Cow<'static, str>>, title: impl Into<HtmlText>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            footer: None,
            utility_classes: None,
            title_classes: None,
            description_classes: None,
            box_classes: None,
            spacing: Cow::Borrowed("8"),
            items_spacing: Cow::Borrowed("12"),
        }
    }

    /// Attach an optional description below the group heading.
    #[must_use]
    pub fn with_description(mut self, description: impl Into<HtmlText>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Attach an optional footer node below the items box.
    #[must_use]
    pub fn with_footer(mut self, footer: Html) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Set caller-owned utility classes on the outer group section container.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Set caller-owned utility classes on the group heading text node.
    #[must_use]
    pub fn with_title_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.title_classes = Some(classes.into());
        self
    }

    /// Set caller-owned utility classes on the optional description text node.
    #[must_use]
    pub fn with_description_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.description_classes = Some(classes.into());
        self
    }

    /// Set caller-owned variant and size classes on the items box container.
    #[must_use]
    pub fn with_box_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.box_classes = Some(classes.into());
        self
    }

    /// Set the spacing between the heading, items box, and optional footer.
    #[must_use]
    pub fn with_spacing(mut self, spacing: impl Into<Cow<'static, str>>) -> Self {
        self.spacing = spacing.into();
        self
    }

    /// Set the spacing between setting items inside the group box.
    #[must_use]
    pub fn with_items_spacing(mut self, spacing: impl Into<Cow<'static, str>>) -> Self {
        self.items_spacing = spacing.into();
        self
    }

    /// Render the settings group around the given item nodes.
    #[must_use]
    pub fn render(&self, items: Vec<Html>) -> Html {
        let mut children = Vec::with_capacity(4);
        children.push(text_node(
            format!("{}-title", self.id).into(),
            self.title_classes.as_ref(),
            self.title.clone(),
        ));
        if let Some(description) = &self.description {
            children.push(text_node(
                format!("{}-description", self.id).into(),
                self.description_classes.as_ref(),
                description.clone(),
            ));
        }
        children.push(stack_node(
            Some(format!("{}-box", self.id).into()),
            None,
            None,
            Some(&self.items_spacing),
            self.box_classes.as_ref(),
            items,
        ));
        if let Some(footer) = &self.footer {
            children.push(footer.clone());
        }
        stack_node(
            Some(self.id.clone().into()),
            None,
            None,
            Some(&self.spacing),
            self.utility_classes.as_ref(),
            children,
        )
    }
}

/// Headless setting row pairing a title and optional description with a control.
#[derive(Clone, Debug)]
pub struct SettingsItem {
    id: Cow<'static, str>,
    title: HtmlText,
    title_id: Option<Cow<'static, str>>,
    description: Option<HtmlText>,
    description_id: Option<Cow<'static, str>>,
    layout: SettingsItemLayout,
    spacing: Option<Cow<'static, str>>,
    copy_spacing: Cow<'static, str>,
    utility_classes: Option<Cow<'static, str>>,
    copy_classes: Option<Cow<'static, str>>,
    title_classes: Option<Cow<'static, str>>,
    description_classes: Option<Cow<'static, str>>,
    divider: Option<Html>,
}

impl SettingsItem {
    /// Create a horizontal settings item with an identifier and title.
    #[must_use]
    pub fn new(id: impl Into<Cow<'static, str>>, title: impl Into<HtmlText>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            title_id: None,
            description: None,
            description_id: None,
            layout: SettingsItemLayout::Horizontal,
            spacing: None,
            copy_spacing: Cow::Borrowed("2"),
            utility_classes: None,
            copy_classes: None,
            title_classes: None,
            description_classes: None,
            divider: None,
        }
    }

    /// Attach an optional description to the setting item.
    #[must_use]
    pub fn with_description(mut self, description: impl Into<HtmlText>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Override the identifier of the title text node.
    #[must_use]
    pub fn with_title_id(mut self, id: impl Into<Cow<'static, str>>) -> Self {
        self.title_id = Some(id.into());
        self
    }

    /// Override the identifier of the description text node.
    #[must_use]
    pub fn with_description_id(mut self, id: impl Into<Cow<'static, str>>) -> Self {
        self.description_id = Some(id.into());
        self
    }

    /// Select the layout direction for the setting item.
    #[must_use]
    pub const fn with_layout(mut self, layout: SettingsItemLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Stack the title, description, and control vertically.
    #[must_use]
    pub const fn with_vertical_layout(mut self) -> Self {
        self.layout = SettingsItemLayout::Vertical;
        self
    }

    /// Override the spacing between the item copy and its control.
    #[must_use]
    pub fn with_spacing(mut self, spacing: impl Into<Cow<'static, str>>) -> Self {
        self.spacing = Some(spacing.into());
        self
    }

    /// Set the spacing between the title and description in horizontal layout.
    #[must_use]
    pub fn with_copy_spacing(mut self, spacing: impl Into<Cow<'static, str>>) -> Self {
        self.copy_spacing = spacing.into();
        self
    }

    /// Set caller-owned utility classes on the item container.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Set caller-owned utility classes on the title and description wrapper.
    #[must_use]
    pub fn with_copy_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.copy_classes = Some(classes.into());
        self
    }

    /// Set caller-owned utility classes on the title text node.
    #[must_use]
    pub fn with_title_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.title_classes = Some(classes.into());
        self
    }

    /// Set caller-owned utility classes on the description text node.
    #[must_use]
    pub fn with_description_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.description_classes = Some(classes.into());
        self
    }

    /// Append an optional divider node after the setting item row.
    #[must_use]
    pub fn with_divider(mut self, divider: Html) -> Self {
        self.divider = Some(divider);
        self
    }

    /// Render the setting item with its trailing or stacked control node.
    #[must_use]
    pub fn render(&self, control: Html) -> Html {
        let title_id: HtmlText = match &self.title_id {
            Some(id) => id.clone().into(),
            None => format!("{}-label", self.id).into(),
        };
        let description_id: HtmlText = match &self.description_id {
            Some(id) => id.clone().into(),
            None => format!("{}-description", self.id).into(),
        };
        let title = text_node(title_id, self.title_classes.as_ref(), self.title.clone());
        let description = self.description.as_ref().map(|text| {
            text_node(
                description_id,
                self.description_classes.as_ref(),
                text.clone(),
            )
        });

        match self.layout {
            SettingsItemLayout::Horizontal => {
                let mut copy_children = Vec::with_capacity(2);
                copy_children.push(title);
                if let Some(description) = description {
                    copy_children.push(description);
                }
                let copy = stack_node(
                    None,
                    None,
                    None,
                    Some(&self.copy_spacing),
                    self.copy_classes.as_ref(),
                    copy_children,
                );
                let default_spacing = Cow::Borrowed("12");
                let spacing = self.spacing.as_ref().unwrap_or(&default_spacing);
                let row = stack_node(
                    Some(self.id.clone().into()),
                    Some("horizontal"),
                    Some("center"),
                    Some(spacing),
                    self.utility_classes.as_ref(),
                    vec![copy, control],
                );
                match &self.divider {
                    Some(divider) => {
                        stack_node(None, None, None, None, None, vec![row, divider.clone()])
                    }
                    None => row,
                }
            }
            SettingsItemLayout::Vertical => {
                let default_spacing = Cow::Borrowed("6");
                let spacing = self.spacing.as_ref().unwrap_or(&default_spacing);
                let mut children = Vec::with_capacity(4);
                children.push(title);
                if let Some(description) = description {
                    children.push(description);
                }
                children.push(control);
                if let Some(divider) = &self.divider {
                    children.push(divider.clone());
                }
                stack_node(
                    Some(self.id.clone().into()),
                    None,
                    None,
                    Some(spacing),
                    self.utility_classes.as_ref(),
                    children,
                )
            }
        }
    }
}
