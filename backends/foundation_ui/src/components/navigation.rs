//! Named navigation controls for application views.

mod reveal_tab_focus;
mod shell;
mod status_bar;
mod welcome;

pub use reveal_tab_focus::RevealTabFocusField;
pub use shell::{
    CardListPresentation, MasterDetailShell, NativeCardList, NativeDetailStyle, ShellLayoutMode,
    SplitView,
};
pub use welcome::{
    WELCOME_ECOSYSTEM_ROWS, WELCOME_FEATURES, WELCOME_LAYER_COLUMNS, WELCOME_LAYER_ROWS,
    WELCOME_LINKS, WelcomeLinkSpec,
};

use alloc::{
    borrow::{Cow, ToOwned},
    collections::BTreeSet,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use core::{
    fmt::Write as _,
    num::{NonZeroU32, NonZeroUsize},
    ops::RangeInclusive,
};

use foundation_ui_traits::{Html, HtmlText};

use super::{
    Button, Slider, Tab,
    overlays::{Popover, Sheet, SheetEdge, Tooltip, TooltipPlacement},
    visuals::Icon,
};
use crate::shared::{
    layout::{
        GRID_CANVAS_CLASS, GRID_CELL_DROP_CLASS, GRID_TILE_CLASS, GRID_TILE_DRAG_CLASS,
        GRID_TILE_HANDLE_CLASS, GRID_TILE_RESIZE_CLASS, RESIZABLE_FIXED_PANE_CLASS,
        RESIZABLE_PANE_CLASS, SPLITTER_HIDDEN_CLASS, SPLITTER_HORIZONTAL_CLASS,
        SPLITTER_REVERSE_CLASS, SPLITTER_TARGET_PREFIX, SPLITTER_VERTICAL_CLASS,
    },
    slider::SliderRange,
    tabs::{REMEMBERED_VIEW_CLASS, RESPONSIVE_TABS_CLASS, REVEAL_TAB_FOCUS_CLASS},
};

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

/// Placement of a disclosure trigger relative to its content region.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CollapsibleTriggerPlacement {
    /// Place the trigger above the content region.
    #[default]
    Top,
    /// Place the trigger below the content region.
    Bottom,
}

/// A named disclosure with a separate trigger and content region.
#[derive(Clone, Debug)]
pub struct Collapsible {
    name: Cow<'static, str>,
    panel: Cow<'static, str>,
    trigger: Button,
    retain_closed: bool,
    disabled: bool,
    container_class: Option<Cow<'static, str>>,
    spacing: Option<Cow<'static, str>>,
    trigger_placement: CollapsibleTriggerPlacement,
    trigger_wrapper_class: Option<Cow<'static, str>>,
    trigger_open_class: Option<Cow<'static, str>>,
    trigger_closed_class: Option<Cow<'static, str>>,
    trigger_tooltip: Option<HtmlText>,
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
            disabled: false,
            container_class: None,
            spacing: None,
            trigger_placement: CollapsibleTriggerPlacement::Top,
            trigger_wrapper_class: None,
            trigger_open_class: None,
            trigger_closed_class: None,
            trigger_tooltip: None,
        }
    }

    /// Preserve closed content as hidden nodes until the application reopens it.
    #[must_use]
    pub fn with_retained_content(mut self, retain: bool) -> Self {
        self.retain_closed = retain;
        self
    }

    /// Disable the disclosure trigger regardless of the enabled flag passed to render.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Set the utility classes on the root disclosure stack.
    #[must_use]
    pub fn with_container_class(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.container_class = Some(classes.into());
        self
    }

    /// Set the vertical spacing between the disclosure header, summary, and content.
    #[must_use]
    pub fn with_spacing(mut self, spacing: impl Into<Cow<'static, str>>) -> Self {
        self.spacing = Some(spacing.into());
        self
    }

    /// Place the trigger above or below the expandable content.
    #[must_use]
    pub const fn with_trigger_placement(mut self, placement: CollapsibleTriggerPlacement) -> Self {
        self.trigger_placement = placement;
        self
    }

    /// Wrap the rendered trigger in a stack with the given utility classes.
    #[must_use]
    pub fn with_trigger_wrapper_class(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.trigger_wrapper_class = Some(classes.into());
        self
    }

    /// Set separate utility classes for the open and closed trigger states.
    #[must_use]
    pub fn with_trigger_classes(
        mut self,
        open: impl Into<Cow<'static, str>>,
        closed: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.trigger_open_class = Some(open.into());
        self.trigger_closed_class = Some(closed.into());
        self
    }

    /// Set the same utility classes for both open and closed trigger states.
    #[must_use]
    pub fn with_trigger_class(self, classes: impl Into<Cow<'static, str>>) -> Self {
        let classes = classes.into();
        self.with_trigger_classes(classes.clone(), classes)
    }

    /// Wrap the trigger in a hover tooltip container with the given caption.
    #[must_use]
    pub fn with_trigger_tooltip(mut self, tooltip: impl Into<HtmlText>) -> Self {
        self.trigger_tooltip = Some(tooltip.into());
        self
    }

    /// Render a 12-pixel chevron that points down when open and right when closed.
    #[must_use]
    pub fn chevron(id: impl Into<Cow<'static, str>>, open: bool) -> Html {
        collapsible_icon(
            id,
            if open {
                "chevron-down"
            } else {
                "chevron-right"
            },
        )
    }

    /// Render a 12-pixel chevron that points up when open and down when closed.
    #[must_use]
    pub fn vertical_chevron(id: impl Into<Cow<'static, str>>, open: bool) -> Html {
        collapsible_icon(id, if open { "chevron-up" } else { "chevron-down" })
    }

    /// Render the trigger button with a custom face, expanded state, and optional tooltip.
    #[must_use]
    pub fn render_trigger(&self, open: bool, enabled: bool, face: Html) -> Html {
        let mut button = self.trigger.clone();
        let classes = if open {
            self.trigger_open_class.as_ref()
        } else {
            self.trigger_closed_class.as_ref()
        };
        if let Some(classes) = classes {
            button = button.with_utility_classes(classes.clone());
        }
        let mut control = button.render_with_content(face, enabled && !self.disabled);
        control.children[0].attributes.push((
            "expanded".into(),
            if open { "true" } else { "false" }.into(),
        ));
        if let Some(tooltip) = &self.trigger_tooltip {
            let mut tip_id = String::from(self.trigger.name());
            tip_id.push_str("-tooltip");
            Tooltip::new(tip_id, tooltip.clone())
                .with_desktop_trigger()
                .render(Some(control))
        } else {
            control
        }
    }

    /// Render a custom disclosure with a styled trigger face, header wrapper, optional summary,
    /// and expandable content nodes.
    #[must_use]
    pub fn render_custom(
        &self,
        open: bool,
        enabled: bool,
        trigger_face: Html,
        wrap_trigger: impl FnOnce(Html) -> Html,
        summary: Option<Html>,
        content: Vec<Html>,
    ) -> Html {
        let mut attributes = Vec::new();
        if !self.name.is_empty() {
            attributes.push(("id".into(), self.name.clone().into()));
        }
        let classes = self
            .container_class
            .clone()
            .unwrap_or(Cow::Borrowed("collapsible"));
        if !classes.is_empty() {
            attributes.push(("class".into(), classes.into()));
        }
        if let Some(spacing) = &self.spacing {
            attributes.push(("spacing".into(), spacing.clone().into()));
        }
        let mut view = Html::view_element("Stack", attributes, false);

        let trigger = self.render_trigger(open, enabled, trigger_face);
        let trigger = if let Some(wrapper_class) = &self.trigger_wrapper_class {
            let mut wrapper = Html::view_element(
                "Stack",
                vec![("class".into(), wrapper_class.clone().into())],
                false,
            );
            wrapper.children.push(trigger);
            wrap_trigger(wrapper)
        } else {
            wrap_trigger(trigger)
        };

        let push_content = |target: &mut Html| {
            if open {
                target.children.extend(content);
            } else if self.retain_closed {
                let mut panel = node(
                    "Stack",
                    self.panel.clone(),
                    "collapsible-content accordion-slide accordion-closed",
                );
                panel.attributes.push(("hidden".into(), "true".into()));
                panel.children.extend(content);
                target.children.push(panel);
            }
        };

        match self.trigger_placement {
            CollapsibleTriggerPlacement::Top => {
                view.children.push(trigger);
                if let Some(summary) = summary {
                    view.children.push(summary);
                }
                push_content(&mut view);
            }
            CollapsibleTriggerPlacement::Bottom => {
                if let Some(summary) = summary {
                    view.children.push(summary);
                }
                push_content(&mut view);
                view.children.push(trigger);
            }
        }
        view
    }

    /// Render a disclosure whose summary and expandable content sit inside a card
    /// while the bottom trigger sits as a sibling after the card.
    #[must_use]
    #[expect(
        clippy::too_many_arguments,
        reason = "Card surface requires explicit id, classes, summary, and content beside trigger"
    )]
    pub fn render_bottom_card(
        &self,
        open: bool,
        enabled: bool,
        card_id: impl Into<Cow<'static, str>>,
        card_class: impl Into<Cow<'static, str>>,
        trigger_face: Html,
        summary: Html,
        content: Vec<Html>,
    ) -> Html {
        let mut outer_attributes = Vec::new();
        if !self.name.is_empty() {
            outer_attributes.push(("id".into(), self.name.clone().into()));
        }
        let outer_classes = self
            .container_class
            .clone()
            .unwrap_or(Cow::Borrowed("collapsible"));
        if !outer_classes.is_empty() {
            outer_attributes.push(("class".into(), outer_classes.into()));
        }
        let mut outer = Html::view_element("Stack", outer_attributes, false);

        let mut card_attributes = vec![("id".into(), card_id.into().into())];
        let card_class = card_class.into();
        if !card_class.is_empty() {
            card_attributes.push(("class".into(), card_class.into()));
        }
        if let Some(spacing) = &self.spacing {
            card_attributes.push(("spacing".into(), spacing.clone().into()));
        }
        let mut card = Html::view_element("Stack", card_attributes, false);
        card.children.push(summary);
        if open {
            card.children.extend(content);
        } else if self.retain_closed {
            let mut panel = node(
                "Stack",
                self.panel.clone(),
                "collapsible-content accordion-slide accordion-closed",
            );
            panel.attributes.push(("hidden".into(), "true".into()));
            panel.children.extend(content);
            card.children.push(panel);
        }

        let trigger = self.render_trigger(open, enabled, trigger_face);
        let trigger = if let Some(wrapper_class) = &self.trigger_wrapper_class {
            let mut wrapper = Html::view_element(
                "Stack",
                vec![("class".into(), wrapper_class.clone().into())],
                false,
            );
            wrapper.children.push(trigger);
            wrapper
        } else {
            trigger
        };

        outer.children.extend([card, trigger]);
        outer
    }

    /// Render a disclosure whose trigger uses a custom face directly above its content.
    #[must_use]
    pub fn render_with_face(
        &self,
        open: bool,
        enabled: bool,
        trigger_face: Html,
        content: Vec<Html>,
    ) -> Html {
        self.render_custom(
            open,
            enabled,
            trigger_face,
            |trigger| trigger,
            None,
            content,
        )
    }

    /// Render the trigger and its available content.
    #[must_use]
    pub fn render(&self, open: bool, enabled: bool, content: Html) -> Html {
        let mut view = node("Stack", self.name.clone(), "collapsible");
        view.children.push(
            self.trigger
                .clone()
                .with_selected(open)
                .render(enabled && !self.disabled),
        );
        if open || self.retain_closed {
            let classes = if open {
                "collapsible-content accordion-slide accordion-open"
            } else {
                "collapsible-content accordion-slide accordion-closed"
            };
            let mut panel = node("Stack", self.panel.clone(), classes);
            panel
                .attributes
                .push(("hidden".into(), if open { "false" } else { "true" }.into()));
            panel.children.push(content);
            view.children.push(panel);
        }
        view
    }
}

fn collapsible_icon(id: impl Into<Cow<'static, str>>, asset: &'static str) -> Html {
    let mut node = Icon::new(id, "")
        .with_utility_classes("icon-tint co-muted")
        .render(asset);
    for key in ["width", "height"] {
        node.attributes.push((key.into(), "12".into()));
    }
    node
}

/// The visual size variant for an accordion header and body.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AccordionSize {
    /// Compact extra-small spacing.
    XSmall,
    /// Small spacing.
    Small,
    /// Default medium spacing.
    #[default]
    Medium,
    /// Large spacing.
    Large,
    /// Custom styled spacing used for framed icon-tile groups.
    Custom,
}

impl AccordionSize {
    /// Return the class and display suffix for this size.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::XSmall => "XSmall",
            Self::Small => "Small",
            Self::Medium => "Medium",
            Self::Large => "Large",
            Self::Custom => "Custom",
        }
    }

    /// Parse a standard size name without regard to case.
    #[must_use]
    pub fn from_label(label: &str) -> Option<Self> {
        if label.eq_ignore_ascii_case("xsmall") {
            Some(Self::XSmall)
        } else if label.eq_ignore_ascii_case("small") {
            Some(Self::Small)
        } else if label.eq_ignore_ascii_case("medium") {
            Some(Self::Medium)
        } else if label.eq_ignore_ascii_case("large") {
            Some(Self::Large)
        } else if label.eq_ignore_ascii_case("custom") {
            Some(Self::Custom)
        } else {
            None
        }
    }
}

/// The outer container border style for a structured accordion.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AccordionStyle {
    /// Render items without an outer border.
    #[default]
    Plain,
    /// Render items inside a bordered container.
    Bordered,
    /// Render items inside an outer rim and inner bordered container.
    Framed,
}

#[derive(Clone, Debug)]
enum AccordionItemKind {
    Disclosure {
        disclosure: Collapsible,
        content: Html,
    },
    Section {
        trigger: Button,
        title: HtmlText,
        icon: Option<Cow<'static, str>>,
        badge: Option<Html>,
        answer: Option<HtmlText>,
        content: Vec<Html>,
    },
}

/// An accordion row with its action, content and availability.
#[derive(Clone, Debug)]
pub struct AccordionItem {
    key: Cow<'static, str>,
    kind: AccordionItemKind,
    enabled: bool,
}

impl AccordionItem {
    /// Pair a stable item key with its disclosure.
    #[must_use]
    pub fn new(key: impl Into<Cow<'static, str>>, disclosure: Collapsible, content: Html) -> Self {
        Self {
            key: key.into(),
            kind: AccordionItemKind::Disclosure {
                disclosure,
                content,
            },
            enabled: true,
        }
    }

    /// Create a structured accordion section with a named trigger button and visible title.
    #[must_use]
    pub fn section(
        key: impl Into<Cow<'static, str>>,
        trigger: Button,
        title: impl Into<HtmlText>,
    ) -> Self {
        Self {
            key: key.into(),
            kind: AccordionItemKind::Section {
                trigger,
                title: title.into(),
                icon: None,
                badge: None,
                answer: None,
                content: Vec::new(),
            },
            enabled: true,
        }
    }

    /// Set whether this item's trigger may change its expansion.
    #[must_use]
    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Attach a leading icon asset name to a structured accordion section.
    #[must_use]
    pub fn with_icon(mut self, asset: impl Into<Cow<'static, str>>) -> Self {
        if let AccordionItemKind::Section { icon, .. } = &mut self.kind {
            let asset = asset.into();
            *icon = (!asset.is_empty()).then_some(asset);
        }
        self
    }

    /// Attach an inline badge next to the title of a structured accordion section.
    #[must_use]
    pub fn with_badge(mut self, badge_node: Html) -> Self {
        if let AccordionItemKind::Section { badge, .. } = &mut self.kind {
            *badge = Some(badge_node);
        }
        self
    }

    /// Set the text answer rendered inside the expandable panel of a structured section.
    #[must_use]
    pub fn with_answer(mut self, text: impl Into<HtmlText>) -> Self {
        if let AccordionItemKind::Section { answer, .. } = &mut self.kind {
            *answer = Some(text.into());
        }
        self
    }

    /// Append an extra content node inside the expandable panel of a structured section.
    #[must_use]
    pub fn with_content(mut self, node: Html) -> Self {
        if let AccordionItemKind::Section { content, .. } = &mut self.kind {
            content.push(node);
        }
        self
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct AccordionTone {
    bold_titles: bool,
    muted_answers: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum AccordionIconDisplay {
    #[default]
    Hidden,
    Plain,
    Tiled,
}

/// How accordion icon keys resolve into rendered asset sources.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum AccordionIconAssets {
    /// Pass bare icon keys directly to the host icon registry.
    #[default]
    BareKeys,
    /// Wrap each icon key with a prefix and suffix such as `"/explorer-media/"` and `".svg"`.
    Affixed {
        /// Prefix prepended before the icon key.
        prefix: Cow<'static, str>,
        /// Suffix appended after the icon key.
        suffix: Cow<'static, str>,
    },
}

impl AccordionIconAssets {
    /// Build an affixed asset resolver with the given prefix and suffix.
    #[must_use]
    pub fn affixed(
        prefix: impl Into<Cow<'static, str>>,
        suffix: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self::Affixed {
            prefix: prefix.into(),
            suffix: suffix.into(),
        }
    }

    /// Choose affixed asset paths for web surfaces and bare keys for native surfaces.
    #[must_use]
    pub fn for_web_assets(
        use_web_assets: bool,
        prefix: impl Into<Cow<'static, str>>,
        suffix: impl Into<Cow<'static, str>>,
    ) -> Self {
        if use_web_assets {
            Self::affixed(prefix, suffix)
        } else {
            Self::BareKeys
        }
    }

    fn resolve(&self, key: &str) -> String {
        match self {
            Self::BareKeys => key.to_string(),
            Self::Affixed { prefix, suffix } => alloc::format!("{prefix}{key}{suffix}"),
        }
    }
}

/// An accordion with either single or multiple expansion.
#[derive(Clone, Debug)]
pub struct Accordion {
    name: Cow<'static, str>,
    multiple: bool,
    open: BTreeSet<Cow<'static, str>>,
    disabled: bool,
    size: AccordionSize,
    style: AccordionStyle,
    icon_display: AccordionIconDisplay,
    tone: AccordionTone,
    icon_assets: AccordionIconAssets,
}

impl Accordion {
    /// Create a closed accordion and set its expansion mode.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, multiple: bool) -> Self {
        Self {
            name: name.into(),
            multiple,
            open: BTreeSet::new(),
            disabled: false,
            size: AccordionSize::Medium,
            style: AccordionStyle::Plain,
            icon_display: AccordionIconDisplay::Hidden,
            tone: AccordionTone::default(),
            icon_assets: AccordionIconAssets::BareKeys,
        }
    }

    /// Set the size variant for structured accordion rows.
    #[must_use]
    pub const fn with_size(mut self, size: AccordionSize) -> Self {
        self.size = size;
        self
    }

    /// Update the size variant in place.
    pub fn set_size(&mut self, size: AccordionSize) {
        self.size = size;
    }

    /// Return the current size variant.
    #[must_use]
    pub const fn size(&self) -> AccordionSize {
        self.size
    }

    /// Set the outer border style for structured accordion rows.
    #[must_use]
    pub const fn with_style(mut self, style: AccordionStyle) -> Self {
        self.style = style;
        self
    }

    /// Disable all rows in the accordion when `disabled` is true.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Update the group disabled flag in place.
    pub fn set_disabled(&mut self, disabled: bool) {
        self.disabled = disabled;
    }

    /// Return whether all rows are disabled.
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Show leading icons on structured rows that define an icon asset.
    #[must_use]
    pub const fn with_icons(mut self, show: bool) -> Self {
        self.icon_display = if show {
            match self.icon_display {
                AccordionIconDisplay::Tiled => AccordionIconDisplay::Tiled,
                AccordionIconDisplay::Hidden | AccordionIconDisplay::Plain => {
                    AccordionIconDisplay::Plain
                }
            }
        } else {
            AccordionIconDisplay::Hidden
        };
        self
    }

    /// Wrap leading icons inside square icon tiles.
    #[must_use]
    pub const fn with_icon_tiles(mut self, tiles: bool) -> Self {
        self.icon_display = if tiles {
            AccordionIconDisplay::Tiled
        } else {
            match self.icon_display {
                AccordionIconDisplay::Hidden => AccordionIconDisplay::Hidden,
                AccordionIconDisplay::Plain | AccordionIconDisplay::Tiled => {
                    AccordionIconDisplay::Plain
                }
            }
        };
        self
    }

    /// Use bold heading styles for enabled structured row titles.
    #[must_use]
    pub const fn with_bold_titles(mut self, bold: bool) -> Self {
        self.tone.bold_titles = bold;
        self
    }

    /// Render answer text in a muted tone inside structured row panels.
    #[must_use]
    pub const fn with_muted_answers(mut self, muted: bool) -> Self {
        self.tone.muted_answers = muted;
        self
    }

    /// Configure how icon keys resolve into rendered asset sources.
    #[must_use]
    pub fn with_icon_asset_mode(mut self, mode: AccordionIconAssets) -> Self {
        self.icon_assets = mode;
        self
    }

    /// Set a prefix and suffix applied to icon asset keys, such as `"/explorer-media/"` and `".svg"`.
    #[must_use]
    pub fn with_icon_assets(
        self,
        prefix: impl Into<Cow<'static, str>>,
        suffix: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.with_icon_asset_mode(AccordionIconAssets::affixed(prefix, suffix))
    }

    /// Toggle an available row and report whether its expansion changed.
    pub fn toggle(&mut self, items: &[AccordionItem], key: &str) -> bool {
        if self.disabled {
            return false;
        }
        let Some(item) = items.iter().find(|item| item.key == key && item.enabled) else {
            return false;
        };
        self.toggle_key(item.key.clone());
        true
    }

    /// Change the mode without closing the current answers.
    pub fn set_multiple(&mut self, multiple: bool) {
        self.multiple = multiple;
    }

    /// Check the open state when rendering a custom row.
    #[must_use]
    pub fn is_open(&self, key: &str) -> bool {
        self.open.contains(key)
    }

    /// Toggle an enabled key after the caller checks a custom row's availability.
    pub fn toggle_key(&mut self, key: impl Into<Cow<'static, str>>) {
        let key = key.into();
        if !self.open.remove(&key) {
            if !self.multiple {
                self.open.clear();
            }
            self.open.insert(key);
        }
    }

    /// Render the provided items in order with their current expansion.
    #[must_use]
    pub fn render(&self, items: &[AccordionItem]) -> Html {
        let structured = items
            .iter()
            .any(|item| matches!(item.kind, AccordionItemKind::Section { .. }));
        if !structured {
            return self.render_disclosures(items);
        }

        let mut rows = Vec::new();
        for (index, item) in items.iter().enumerate() {
            if !rows.is_empty() {
                rows.push(
                    Separator::new(
                        alloc::format!("{}-divider-{index}", self.name),
                        SeparatorAxis::Horizontal,
                        false,
                    )
                    .with_utility_classes("accordion-divider")
                    .render(None),
                );
            }
            let open = self.open.contains(&item.key);
            let enabled = item.enabled && !self.disabled;
            match &item.kind {
                AccordionItemKind::Disclosure {
                    disclosure,
                    content,
                } => rows.push(disclosure.render(open, enabled, content.clone())),
                AccordionItemKind::Section {
                    trigger,
                    title,
                    icon,
                    badge,
                    answer,
                    content,
                } => {
                    rows.push(self.render_section_header(
                        trigger,
                        title,
                        icon.as_deref(),
                        badge.as_ref(),
                        open,
                        enabled,
                    ));
                    rows.push(self.render_section_body(
                        trigger.name(),
                        answer.as_ref(),
                        content,
                        open,
                    ));
                }
            }
        }
        self.wrap_styled_rows(rows)
    }

    fn render_disclosures(&self, items: &[AccordionItem]) -> Html {
        let mut view = node("Stack", self.name.clone(), "accordion");
        view.children.extend(items.iter().filter_map(|item| {
            let AccordionItemKind::Disclosure {
                disclosure,
                content,
            } = &item.kind
            else {
                return None;
            };
            Some(disclosure.render(
                self.open.contains(&item.key),
                item.enabled && !self.disabled,
                content.clone(),
            ))
        }));
        view
    }

    fn render_section_header(
        &self,
        trigger: &Button,
        title: &HtmlText,
        icon: Option<&str>,
        badge: Option<&Html>,
        open: bool,
        enabled: bool,
    ) -> Html {
        let id = trigger.name();
        let size = self.size.as_str();
        let leading = match (self.icon_display, icon) {
            (AccordionIconDisplay::Hidden, _) | (_, None) => None,
            (AccordionIconDisplay::Plain, Some(asset)) => Some(accordion_glyph(
                alloc::format!("{id}-icon"),
                asset,
                &self.icon_assets,
                false,
            )),
            (AccordionIconDisplay::Tiled, Some(asset)) => {
                let glyph = accordion_glyph(
                    alloc::format!("{id}-icon"),
                    asset,
                    &self.icon_assets,
                    false,
                );
                let mut icon_tile = node(
                    "Stack",
                    alloc::format!("{id}-tile").into(),
                    "accordion-tile",
                );
                icon_tile.attributes.push(("align".into(), "center".into()));
                icon_tile.children.push(glyph);
                Some(icon_tile)
            }
        };
        let trailing = enabled.then(|| {
            accordion_glyph(
                alloc::format!("{id}-chevron"),
                if open { "chevron-up" } else { "chevron-down" },
                &self.icon_assets,
                true,
            )
        });
        let title_class = if !enabled {
            "accordion-heading accordion-muted"
        } else if self.tone.bold_titles {
            "accordion-heading accordion-bold"
        } else {
            "accordion-heading"
        };
        let mut title_node = node("Text", alloc::format!("{id}-title").into(), title_class);
        title_node.children.push(Html {
            text: Some(title.clone()),
            ..Html::new()
        });
        let mut face = Html::view_element(
            "Stack",
            vec![
                ("class".into(), "accordion-face".into()),
                ("axis".into(), "horizontal".into()),
                ("spacing".into(), "8".into()),
            ],
            false,
        );
        if let Some(leading) = leading {
            face.children.push(leading);
        }
        face.children.push(title_node);
        if let Some(badge) = badge {
            face.children.push(badge.clone());
        }
        face.children.push(Html::view_element(
            "Stack",
            vec![("class".into(), "accordion-grow".into())],
            false,
        ));
        if let Some(trailing) = trailing {
            face.children.push(trailing);
        }

        let mut header = trigger
            .clone()
            .with_utility_classes(alloc::format!("accordion-header accordion-header-{size}"))
            .render_with_content(face, enabled);
        header.children[0].attributes.push((
            "expanded".into(),
            if open { "true" } else { "false" }.into(),
        ));
        header
    }

    fn render_section_body(
        &self,
        id: &str,
        answer: Option<&HtmlText>,
        content: &[Html],
        open: bool,
    ) -> Html {
        let body_id = alloc::format!("{id}-body");
        if !open {
            return Html::view_element(
                "Stack",
                vec![
                    ("id".into(), body_id.into()),
                    ("class".into(), "accordion-slide accordion-closed".into()),
                    ("spacing".into(), "0".into()),
                ],
                false,
            );
        }
        let body_class = alloc::format!(
            "accordion-slide accordion-open accordion-wide accordion-body-{}",
            self.size.as_str()
        );
        let mut body = Html::view_element(
            "Stack",
            vec![
                ("id".into(), body_id.into()),
                ("class".into(), body_class.into()),
                ("spacing".into(), "12".into()),
            ],
            false,
        );
        if let Some(answer) = answer {
            let answer_class = if self.tone.muted_answers {
                "accordion-answer accordion-muted"
            } else {
                "accordion-answer"
            };
            let mut answer_node = node("Text", alloc::format!("{id}-answer").into(), answer_class);
            answer_node.children.push(Html {
                text: Some(answer.clone()),
                ..Html::new()
            });
            body.children.push(answer_node);
        }
        body.children.extend(content.iter().cloned());
        body
    }

    fn wrap_styled_rows(&self, rows: Vec<Html>) -> Html {
        match self.style {
            AccordionStyle::Plain => {
                let mut view = node("Stack", self.name.clone(), "accordion-group");
                view.attributes.push(("spacing".into(), "0".into()));
                view.children = rows;
                view
            }
            AccordionStyle::Bordered => {
                let mut view = node(
                    "Stack",
                    self.name.clone(),
                    "accordion-group accordion-border",
                );
                view.attributes.push(("spacing".into(), "0".into()));
                view.children = rows;
                view
            }
            AccordionStyle::Framed => {
                let mut inner = Html::view_element(
                    "Stack",
                    vec![
                        ("class".into(), "accordion-wide accordion-border".into()),
                        ("spacing".into(), "0".into()),
                    ],
                    false,
                );
                inner.children = rows;
                let mut outer = node("Stack", self.name.clone(), "accordion-group accordion-rim");
                outer.attributes.push(("spacing".into(), "0".into()));
                outer.children.push(inner);
                outer
            }
        }
    }
}

fn accordion_glyph(id: String, key: &str, assets: &AccordionIconAssets, chevron: bool) -> Html {
    let path = assets.resolve(key);
    let class = if chevron {
        "icon-tint accordion-glyph accordion-muted accordion-chevron"
    } else {
        "icon-tint accordion-glyph accordion-muted"
    };
    let mut icon = Icon::new(id, "").with_utility_classes(class).render(path);
    for dimension in ["width", "height"] {
        icon.attributes.push((dimension.into(), "16".into()));
    }
    icon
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
    chevrons: Option<(HtmlText, HtmlText)>,
}

impl Breadcrumb {
    /// Set the root name and reading direction.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, right_to_left: bool) -> Self {
        Self {
            name: name.into(),
            right_to_left,
            chevrons: None,
        }
    }

    /// Supply the left and right icon assets for an unframed trail.
    /// The reading direction selects the separator between each pair of items.
    #[must_use]
    pub fn with_chevrons(mut self, left: impl Into<HtmlText>, right: impl Into<HtmlText>) -> Self {
        self.chevrons = Some((left.into(), right.into()));
        self
    }

    fn separator(&self, index: usize, fallback: &'static str) -> Html {
        let Some((left, right)) = &self.chevrons else {
            return label(fallback);
        };
        let source = if self.right_to_left { left } else { right };
        let name = alloc::format!("{}-separator-{index}", self.name);
        let mut icon = node("Image", name.into(), "icon icon-tint breadcrumb-separator");
        icon.attributes.extend([
            ("source".into(), source.clone()),
            ("width".into(), "14".into()),
            ("height".into(), "14".into()),
        ]);
        icon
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
        if self.chevrons.is_some() {
            view.attributes.extend([
                ("spacing".into(), "6".into()),
                ("align".into(), "center".into()),
            ]);
        }
        for (index, item) in path.iter().enumerate() {
            if index != 0 {
                view.children.push(self.separator(index - 1, divider));
            }
            let (link, location) = if self.chevrons.is_none() {
                ("breadcrumb-route", "")
            } else if index + 1 == path.len() {
                (
                    "breadcrumb-route breadcrumb-current",
                    "breadcrumb-location breadcrumb-current",
                )
            } else {
                (
                    "breadcrumb-route breadcrumb-muted",
                    "breadcrumb-location breadcrumb-muted",
                )
            };
            let child = match item {
                BreadcrumbItem::Route(button, enabled) => {
                    button.clone().append_class(link).render(*enabled)
                }
                BreadcrumbItem::Location(name, title) => {
                    let mut location = node("Text", name.clone(), location);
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

/// The visual container style of a `GroupBox`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum GroupBoxVariant {
    /// Borderless transparent content area.
    #[default]
    Default,
    /// Filled secondary surface content area.
    Filled,
    /// One-pixel bordered content area.
    Outlined,
}

impl GroupBoxVariant {
    const fn class(self) -> &'static str {
        match self {
            Self::Default => "group-box-default",
            Self::Filled => "group-box-filled",
            Self::Outlined => "group-box-outlined",
        }
    }
}

/// A labelled group with independent child controls.
#[derive(Clone, Debug)]
pub struct GroupBox {
    name: Cow<'static, str>,
    title: Option<HtmlText>,
    classes: &'static str,
    variant: GroupBoxVariant,
    title_id: Option<Cow<'static, str>>,
    title_classes: Option<Cow<'static, str>>,
    content_id: Option<Cow<'static, str>>,
    content_classes: Option<Cow<'static, str>>,
}

impl GroupBox {
    /// Set the group name and optional title.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, title: Option<HtmlText>) -> Self {
        Self {
            name: name.into(),
            title,
            classes: "group-box",
            variant: GroupBoxVariant::Default,
            title_id: None,
            title_classes: None,
            content_id: None,
            content_classes: None,
        }
    }

    /// Set the group style classes.
    #[must_use]
    pub fn with_style(mut self, classes: &'static str) -> Self {
        self.classes = classes;
        self
    }

    /// Set the visual container variant for the group content area.
    #[must_use]
    pub const fn with_variant(mut self, variant: GroupBoxVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Assign a stable ID to the optional title text element.
    #[must_use]
    pub fn with_title_id(mut self, id: impl Into<Cow<'static, str>>) -> Self {
        self.title_id = Some(id.into());
        self
    }

    /// Set style classes on the optional title text element.
    #[must_use]
    pub fn with_title_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.title_classes = Some(classes.into());
        self
    }

    /// Assign a stable ID to the inner content container.
    #[must_use]
    pub fn with_content_id(mut self, id: impl Into<Cow<'static, str>>) -> Self {
        self.content_id = Some(id.into());
        self
    }

    /// Set style classes on the inner content container.
    #[must_use]
    pub fn with_content_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.content_classes = Some(classes.into());
        self
    }

    /// Render the title, content and optional footer.
    #[must_use]
    pub fn render(&self, contents: Vec<Html>, footer: Option<Html>) -> Html {
        let mut view = node("Stack", self.name.clone(), self.classes);
        let structured = self.variant != GroupBoxVariant::Default
            || self.title_id.is_some()
            || self.title_classes.is_some()
            || self.content_id.is_some()
            || self.content_classes.is_some();
        if let Some(title) = &self.title {
            view.attributes.push(("a11y_label".into(), title.clone()));
            let mut title_node = label(title.clone());
            if let Some(title_id) = &self.title_id {
                title_node
                    .attributes
                    .push(("id".into(), title_id.clone().into()));
            }
            if let Some(title_classes) = &self.title_classes {
                title_node
                    .attributes
                    .push(("class".into(), title_classes.clone().into()));
            }
            view.children.push(title_node);
        }
        if structured {
            let mut content_classes = String::from(self.variant.class());
            if let Some(extra) = self
                .content_classes
                .as_deref()
                .filter(|extra| !extra.is_empty())
            {
                content_classes.push(' ');
                content_classes.push_str(extra);
            }
            let mut attrs = vec![("class".into(), content_classes.into())];
            if let Some(content_id) = &self.content_id {
                attrs.insert(0, ("id".into(), content_id.clone().into()));
            }
            let mut box_body = Html::view_element("Stack", attrs, false);
            box_body.children.extend(contents);
            view.children.push(box_body);
        } else {
            view.children.extend(contents);
        }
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
    classes: Cow<'static, str>,
    label_classes: Cow<'static, str>,
    label_name: Option<Cow<'static, str>>,
}

impl Separator {
    /// Set the stable name, direction and line style.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, axis: SeparatorAxis, dashed: bool) -> Self {
        Self {
            name: name.into(),
            axis,
            dashed,
            classes: Cow::Borrowed(""),
            label_classes: Cow::Borrowed("separator-label"),
            label_name: None,
        }
    }

    /// Append utility classes to the separator element.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.classes = classes.into();
        self
    }

    /// Append utility classes to the optional separator label.
    #[must_use]
    pub fn with_label_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        let extra = classes.into();
        if !extra.is_empty() {
            self.label_classes = format!("separator-label {extra}").into();
        }
        self
    }

    /// Set a custom identifier on the optional separator label.
    #[must_use]
    pub fn with_label_name(mut self, name: impl Into<Cow<'static, str>>) -> Self {
        self.label_name = Some(name.into());
        self
    }

    /// Render a decorative or labelled separator.
    #[must_use]
    pub fn render(&self, title: Option<HtmlText>) -> Html {
        let (direction, base) = match (self.axis, self.dashed) {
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
        let classes = if self.classes.is_empty() {
            Cow::Borrowed(base)
        } else {
            Cow::Owned(format!("{base} {}", self.classes))
        };
        let mut view = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("class".into(), classes.into()),
            ],
            false,
        );
        axis(&mut view, direction);
        if let Some(title) = title {
            let label_id = self
                .label_name
                .clone()
                .unwrap_or_else(|| Cow::Owned(format!("{}-label", self.name)));
            let mut text = Html::view_element(
                "Text",
                vec![
                    ("id".into(), label_id.into()),
                    ("class".into(), self.label_classes.clone().into()),
                ],
                false,
            );
            text.children.push(Html {
                text: Some(title),
                ..Html::new()
            });
            view.children.push(text);
        }
        view
    }
}

/// A status bar with logical start, center, and end slots.
#[derive(Clone, Debug)]
pub struct StatusBar {
    name: Cow<'static, str>,
    classes: Cow<'static, str>,
}

impl StatusBar {
    /// Set the name of the status area.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>) -> Self {
        Self {
            name: name.into(),
            classes: Cow::Borrowed(""),
        }
    }

    /// Append utility classes to the status bar container.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.classes = classes.into();
        self
    }

    /// Render the provided slots in logical order.
    #[must_use]
    pub fn render(&self, start: Option<Html>, center: Option<Html>, end: Option<Html>) -> Html {
        let base = match (start.is_some(), end.is_some()) {
            (true, true) => "status-bar status-bar-both-ends",
            (true, false) => "status-bar status-bar-start",
            (false, true) => "status-bar status-bar-end",
            (false, false) => "status-bar status-bar-center",
        };
        let classes = if self.classes.is_empty() {
            Cow::Borrowed(base)
        } else {
            Cow::Owned(format!("{base} {}", self.classes))
        };
        let mut view = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("class".into(), classes.into()),
            ],
            false,
        );
        axis(&mut view, "horizontal");
        view.children
            .extend(start.into_iter().chain(center).chain(end));
        view
    }
}

/// A zero-based column and row in a grid.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct GridCell {
    /// The column in the grid.
    pub column: usize,
    /// The row in the grid.
    pub row: usize,
}

impl GridCell {
    /// Set a column and a row.
    #[must_use]
    pub const fn new(column: usize, row: usize) -> Self {
        Self { column, row }
    }
}

/// The committed position of a named tile.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GridTile {
    name: Cow<'static, str>,
    cell: GridCell,
}

impl GridTile {
    /// Associate a stable tile name with its first position.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, cell: GridCell) -> Self {
        Self {
            name: name.into(),
            cell,
        }
    }
}

/// A named grid with a caller-controlled column count and optional tile positions.
#[derive(Clone, Debug)]
pub struct GridLayout {
    name: Cow<'static, str>,
    columns: NonZeroUsize,
    placements: Vec<GridTile>,
    editing: bool,
}

impl GridLayout {
    /// Set the layout name and number of columns.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, columns: NonZeroUsize) -> Self {
        Self {
            name: name.into(),
            columns,
            placements: Vec::new(),
            editing: false,
        }
    }

    /// Set tile positions and reject repeated names or occupied cells.
    #[must_use]
    pub fn with_placements(
        mut self,
        placements: impl IntoIterator<Item = GridTile>,
    ) -> Option<Self> {
        let mut names = BTreeSet::new();
        let mut cells = BTreeSet::new();
        self.placements.clear();
        for tile in placements {
            if tile.name.is_empty()
                || tile.cell.column >= self.columns.get()
                || !names.insert(tile.name.clone())
                || !cells.insert(tile.cell)
            {
                return None;
            }
            self.placements.push(tile);
        }
        Some(self)
    }

    /// Permit placement changes in edit mode.
    pub fn set_editing(&mut self, editing: bool) {
        self.editing = editing;
    }

    /// Return a tile's committed cell.
    #[must_use]
    pub fn placement(&self, name: &str) -> Option<GridCell> {
        self.placements
            .iter()
            .find(|tile| tile.name == name)
            .map(|tile| tile.cell)
    }

    /// Move a named tile into an available cell and report a change.
    pub fn move_tile(&mut self, name: &str, target: GridCell) -> bool {
        if !self.editing
            || target.column >= self.columns.get()
            || self.placements.iter().any(|tile| tile.cell == target)
        {
            return false;
        }
        let Some(tile) = self.placements.iter_mut().find(|tile| tile.name == name) else {
            return false;
        };
        tile.cell = target;
        true
    }

    /// Render a tile command. Edit mode also permits the user to drag the tile.
    #[must_use]
    pub fn tile_handle(&self, name: &str, button: Button) -> Html {
        let button = button.with_value(name.to_string());
        if self.editing && self.placement(name).is_some() {
            button.append_class(GRID_TILE_DRAG_CLASS).render(true)
        } else {
            button.render(true)
        }
    }

    /// Render an available drop target for the cell.
    #[must_use]
    pub fn cell_target(&self, cell: GridCell, button: Button) -> Html {
        let available = self.editing
            && cell.column < self.columns.get()
            && !self.placements.iter().any(|tile| tile.cell == cell);
        button.append_class(GRID_CELL_DROP_CLASS).render(available)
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
    bounds: SliderRange,
    initial: u32,
    size: u32,
    divider: Option<ResizeControl>,
    fixed: bool,
}

#[derive(Clone, Debug)]
struct ResizeControl {
    name: Cow<'static, str>,
    label: HtmlText,
    action: Cow<'static, str>,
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
        let bounds = SliderRange::including_fixed(*bounds.start(), *bounds.end(), NonZeroU32::MIN)?;
        let size = requested.clamp(bounds.min(), bounds.max());
        Some(Self {
            name: name.into(),
            pane_name: pane_name.into(),
            bounds,
            initial: size,
            size,
            divider: None,
            fixed: false,
        })
    }

    /// Set the named divider and its registered resize action.
    #[must_use]
    pub fn with_divider(
        mut self,
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.divider = Some(ResizeControl {
            name: name.into(),
            label: label.into(),
            action: action.into(),
        });
        self
    }

    /// Keep the named pane size when the surrounding layout changes.
    #[must_use]
    pub fn with_fixed_pane(mut self) -> Self {
        self.fixed = true;
        self
    }

    /// Return the committed pane size.
    #[must_use]
    pub fn size(&self) -> u32 {
        self.size
    }

    /// Restore the initial pane size and report a change.
    pub fn reset(&mut self) -> bool {
        self.resize(self.initial)
    }

    /// Apply a requested size and report a change within the bounds.
    pub fn resize(&mut self, requested: u32) -> bool {
        let size = requested.clamp(self.bounds.min(), self.bounds.max());
        let changed = self.size != size;
        self.size = size;
        changed
    }

    /// Render the bounded pane and its neighboring content.
    #[must_use]
    pub fn render(&self, pane: Html, neighbor: Html, vertical: bool) -> Html {
        let mut first = node("Stack", self.pane_name.clone(), RESIZABLE_PANE_CLASS);
        if self.fixed {
            first
                .attributes
                .retain(|(name, _)| name.name() != Some("class"));
            let classes = alloc::format!("{RESIZABLE_PANE_CLASS} {RESIZABLE_FIXED_PANE_CLASS}");
            first.attributes.push(("class".into(), classes.into()));
        }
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
        view.children.push(first);
        if let Some(divider) = self.divider.as_ref() {
            let min = self.bounds.min();
            let max = self.bounds.max();
            let range = self.bounds;
            let mut control = Slider::new(
                divider.name.clone(),
                divider.label.clone(),
                range,
                divider.action.clone(),
            )
            .render(self.size, min != max);
            let class = if vertical {
                SPLITTER_VERTICAL_CLASS
            } else {
                SPLITTER_HORIZONTAL_CLASS
            };
            control.attributes.push(("class".into(), class.into()));
            view.children.push(control);
        }
        view.children.push(neighbor);
        view
    }
}

/// Compaction strategy for a coordinate-placed `GridBoard`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum GridCompact {
    /// Compact items upward toward row zero.
    #[default]
    Vertical,
    /// Compact items leftward toward column zero.
    Horizontal,
    /// Keep items at their placed coordinates without automatic compaction.
    Free,
}

/// A positioned and size-bounded item inside a `GridBoard`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GridItem {
    /// Stable item identifier.
    pub id: Cow<'static, str>,
    /// Zero-based starting column.
    pub x: usize,
    /// Zero-based starting row.
    pub y: usize,
    /// Column span.
    pub w: usize,
    /// Row span.
    pub h: usize,
    /// Minimum column span.
    pub min_w: usize,
    /// Minimum row span.
    pub min_h: usize,
    /// Optional maximum column span.
    pub max_w: Option<usize>,
    /// Optional maximum row span.
    pub max_h: Option<usize>,
    /// Whether the item is locked in place and cannot move or resize.
    pub pinned: bool,
    /// Whether dragging is restricted to a nested handle element.
    pub drag_from_handle_only: bool,
}

impl GridItem {
    /// Create a movable, resizable item at `(x, y)` with span `(w, h)`.
    #[must_use]
    pub fn new(id: impl Into<Cow<'static, str>>, x: usize, y: usize, w: usize, h: usize) -> Self {
        Self {
            id: id.into(),
            x,
            y,
            w: w.max(1),
            h: h.max(1),
            min_w: 1,
            min_h: 1,
            max_w: None,
            max_h: None,
            pinned: false,
            drag_from_handle_only: false,
        }
    }

    /// Set inclusive minimum column and row spans.
    #[must_use]
    pub fn with_min_size(mut self, min_w: usize, min_h: usize) -> Self {
        self.min_w = min_w.max(1);
        self.min_h = min_h.max(1);
        self
    }

    /// Set inclusive maximum column and row spans.
    #[must_use]
    pub const fn with_max_size(mut self, max_w: usize, max_h: usize) -> Self {
        self.max_w = Some(max_w);
        self.max_h = Some(max_h);
        self
    }

    /// Lock this item in place so other tiles flow around it.
    #[must_use]
    pub const fn with_pinned(mut self, pinned: bool) -> Self {
        self.pinned = pinned;
        self
    }

    /// Restrict pointer dragging to the nested handle element.
    #[must_use]
    pub const fn with_drag_handle_only(mut self, handle_only: bool) -> Self {
        self.drag_from_handle_only = handle_only;
        self
    }

    const fn row_end(&self) -> usize {
        self.y + self.h
    }

    const fn col_end(&self) -> usize {
        self.x + self.w
    }

    const fn rect(&self) -> GridRect {
        GridRect {
            x: self.x,
            y: self.y,
            w: self.w,
            h: self.h,
        }
    }

    fn clamp_size(&self, w: usize, h: usize, columns: usize) -> (usize, usize) {
        let max_w = self
            .max_w
            .unwrap_or(usize::MAX)
            .min(columns.saturating_sub(self.x))
            .max(1);
        let max_h = self.max_h.unwrap_or(usize::MAX).max(1);
        (
            w.clamp(self.min_w.min(max_w), max_w),
            h.clamp(self.min_h.min(max_h), max_h),
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct GridRect {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
}

impl GridRect {
    const fn overlaps(&self, other: &Self) -> bool {
        self.x < other.x + other.w
            && other.x < self.x + self.w
            && self.y < other.y + other.h
            && other.y < self.y + self.h
    }
}

/// A coordinate-placed grid supporting drag, corner resize, collision prevention, and compaction.
#[derive(Clone, Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Tracks independent GridLayout presentation and interaction switches"
)]
pub struct GridBoard {
    id: Cow<'static, str>,
    columns: NonZeroUsize,
    row_height: u32,
    gap: u32,
    compact: GridCompact,
    prevent_collision: bool,
    one_column: bool,
    one_column_explicit: bool,
    editable: bool,
    items: Vec<GridItem>,
    initial: Vec<GridItem>,
    selected: Option<String>,
    changed: bool,
}

impl GridBoard {
    /// Create a new grid board with initial items.
    #[must_use]
    pub fn new(
        id: impl Into<Cow<'static, str>>,
        columns: NonZeroUsize,
        items: Vec<GridItem>,
    ) -> Self {
        Self {
            id: id.into(),
            columns,
            row_height: 40,
            gap: 12,
            compact: GridCompact::Vertical,
            prevent_collision: false,
            one_column: false,
            one_column_explicit: false,
            editable: true,
            initial: items.clone(),
            items,
            selected: None,
            changed: false,
        }
    }

    /// Set the pixel height of a single row.
    #[must_use]
    pub const fn with_row_height(mut self, row_height: u32) -> Self {
        self.row_height = row_height;
        self
    }

    /// Set the pixel gap between cells.
    #[must_use]
    pub const fn with_gap(mut self, gap: u32) -> Self {
        self.gap = gap;
        self
    }

    /// Set the compaction mode.
    #[must_use]
    pub const fn with_compact(mut self, compact: GridCompact) -> Self {
        self.compact = compact;
        self
    }

    /// Set whether items may be moved or resized.
    #[must_use]
    pub const fn with_editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        self
    }

    /// Return the current compaction mode.
    #[must_use]
    pub const fn compact_mode(&self) -> GridCompact {
        self.compact
    }

    /// Return whether collision prevention is enabled.
    #[must_use]
    pub const fn prevents_collision(&self) -> bool {
        self.prevent_collision
    }

    /// Return whether single-column reading mode is enabled.
    #[must_use]
    pub const fn is_one_column(&self) -> bool {
        self.one_column
    }

    /// Return whether single-column mode is active, defaulting to true on mobile viewports.
    #[must_use]
    pub const fn is_one_column_for_mobile(&self, mobile: bool) -> bool {
        if self.one_column_explicit {
            self.one_column
        } else {
            self.one_column || mobile
        }
    }

    /// Return whether editing is enabled.
    #[must_use]
    pub const fn is_editable(&self) -> bool {
        self.editable
    }

    /// Return the currently selected item identifier.
    #[must_use]
    pub fn selected(&self) -> Option<&str> {
        self.selected.as_deref()
    }

    /// Return all items in declaration order.
    #[must_use]
    pub fn items(&self) -> &[GridItem] {
        &self.items
    }

    /// Look up one item by identifier.
    #[must_use]
    pub fn item(&self, id: &str) -> Option<&GridItem> {
        self.items.iter().find(|item| item.id == id)
    }

    /// Select an item without changing layout bounds.
    pub fn select(&mut self, id: &str) -> bool {
        if self.item(id).is_none() {
            return false;
        }
        let next = Some(id.to_owned());
        let updated = self.selected != next;
        self.selected = next;
        updated
    }

    /// Change the compaction mode and normalize the layout.
    pub fn set_compact(&mut self, compact: GridCompact) {
        self.compact = compact;
        self.normalize();
    }

    /// Toggle collision prevention.
    pub fn set_prevent_collision(&mut self, prevent: bool) {
        self.prevent_collision = prevent;
    }

    /// Toggle one-column presentation without altering stored item bounds.
    pub fn set_one_column(&mut self, one_column: bool) {
        self.one_column = one_column;
        self.one_column_explicit = true;
    }

    /// Toggle item editing.
    pub fn set_editable(&mut self, editable: bool) {
        self.editable = editable;
    }

    /// Restore the initial item bounds while keeping the compaction mode and selection.
    pub fn reset(&mut self) {
        self.items.clone_from(&self.initial);
        self.normalize();
        self.changed = false;
    }

    /// Move an item to `(col, row)`, obeying editability, pinning, and collision rules.
    pub fn move_item(&mut self, id: &str, col: usize, row: usize) -> bool {
        let Some(idx) = self.items.iter().position(|item| item.id == id) else {
            return false;
        };
        self.selected = Some(id.to_owned());
        if !self.editable || self.one_column || self.items[idx].pinned {
            return false;
        }
        let columns = self.columns.get();
        let col = col.min(columns.saturating_sub(self.items[idx].w));
        let mut next = self.items.clone();
        if self.prevent_collision {
            let mut probe = next[idx].rect();
            probe.x = col;
            probe.y = row;
            if grid_any_collision(&next, probe, idx) {
                return false;
            }
        }
        GridPush::new(self.compact, next.len()).move_element(
            &mut next,
            idx,
            Some(col),
            Some(row),
            true,
        );
        grid_settle(&mut next, columns, self.compact, Some(idx));
        if next == self.items {
            false
        } else {
            self.items = next;
            self.changed = true;
            true
        }
    }

    /// Resize an item to `(w, h)` within its configured limits.
    pub fn resize_item(&mut self, id: &str, w: usize, h: usize) -> bool {
        let Some(idx) = self.items.iter().position(|item| item.id == id) else {
            return false;
        };
        self.selected = Some(id.to_owned());
        if !self.editable || self.one_column || self.items[idx].pinned {
            return false;
        }
        let columns = self.columns.get();
        let mut next = self.items.clone();
        let (w, h) = next[idx].clamp_size(w, h, columns);
        let start = next[idx].clone();
        let fits = |w: usize, h: usize, items: &[GridItem]| {
            let probe = GridRect {
                w,
                h,
                ..start.rect()
            };
            !items
                .iter()
                .enumerate()
                .any(|(other, item)| other != idx && item.pinned && probe.overlaps(&item.rect()))
        };
        let Some((w, h)) = [(w, h), (w, start.h), (start.w, h)]
            .into_iter()
            .find(|&(w, h)| fits(w, h, &next))
        else {
            return false;
        };
        next[idx].w = w;
        next[idx].h = h;
        if self.prevent_collision && grid_any_collision(&next, next[idx].rect(), idx) {
            return false;
        }
        let mut push = GridPush::new(self.compact, next.len());
        push.moved[idx] = true;
        for other in grid_collisions(&next, grid_sorted_indices(&next, self.compact), idx) {
            let below = next[idx].row_end();
            push.move_element(&mut next, other, None, Some(below), false);
        }
        grid_settle(&mut next, columns, self.compact, Some(idx));
        if next == self.items {
            false
        } else {
            self.items = next;
            self.changed = true;
            true
        }
    }

    /// Step the item position or size from a keyboard arrow command.
    pub fn step_item(&mut self, id: &str, dx: isize, dy: isize, resize: bool) -> bool {
        let Some(item) = self.item(id).cloned() else {
            return false;
        };
        if resize {
            let next_w = usize::try_from((item.w.cast_signed() + dx).max(1)).unwrap_or(1);
            let next_h = usize::try_from((item.h.cast_signed() + dy).max(1)).unwrap_or(1);
            self.resize_item(id, next_w, next_h)
        } else {
            let next_x = usize::try_from((item.x.cast_signed() + dx).max(0)).unwrap_or(0);
            let next_y = usize::try_from((item.y.cast_signed() + dy).max(0)).unwrap_or(0);
            self.move_item(id, next_x, next_y)
        }
    }

    /// Apply a serialized grid interaction command (`select:`, `move:`, `resize:`, `key:`).
    pub fn apply_command(&mut self, command: &str) -> bool {
        if let Some(id) = command.strip_prefix("select:") {
            return self.select(id);
        }
        if let Some(rest) = command.strip_prefix("move:") {
            let mut parts = rest.split(':');
            if let (Some(id), Some(col), Some(row)) = (
                parts.next(),
                parts.next().and_then(|v| v.parse::<usize>().ok()),
                parts.next().and_then(|v| v.parse::<usize>().ok()),
            ) {
                return self.move_item(id, col, row);
            }
        }
        if let Some(rest) = command.strip_prefix("resize:") {
            let mut parts = rest.split(':');
            if let (Some(id), Some(w), Some(h)) = (
                parts.next(),
                parts.next().and_then(|v| v.parse::<usize>().ok()),
                parts.next().and_then(|v| v.parse::<usize>().ok()),
            ) {
                return self.resize_item(id, w, h);
            }
        }
        if let Some(rest) = command.strip_prefix("key:") {
            if let Some((key, id)) = rest.split_once(':') {
                let (shift, dir) = match key.strip_prefix("shift-") {
                    Some(dir) => (true, dir),
                    None => (false, key),
                };
                let (dx, dy) = match dir {
                    "left" => (-1, 0),
                    "right" => (1, 0),
                    "up" => (0, -1),
                    "down" => (0, 1),
                    _ => return false,
                };
                return self.step_item(id, dx, dy, shift);
            }
        }
        false
    }

    /// Format the saved layout report string matching `gpui-kit`.
    #[must_use]
    pub fn layout_report(&self) -> String {
        if !self.changed {
            return match &self.selected {
                Some(selected) => format!("Selected: {selected}"),
                None => String::from("Rearrange a tile to see the saved layout."),
            };
        }
        self.items
            .iter()
            .map(|item| format!("{} ({}, {}) {}×{}", item.id, item.x, item.y, item.w, item.h))
            .collect::<Vec<_>>()
            .join(" · ")
    }

    fn normalize(&mut self) {
        grid_normalize(&mut self.items, self.columns.get(), self.compact);
    }

    /// Render the coordinate-placed grid canvas and all tiles.
    #[must_use]
    pub fn render(
        &self,
        action: &str,
        attach_state: bool,
        tile_id_prefix: &str,
        render_item: impl Fn(&GridItem, bool, bool) -> Html,
    ) -> Html {
        self.render_for_mobile(false, action, attach_state, tile_id_prefix, render_item)
    }

    /// Render the grid canvas, defaulting to a single-column vertical stack when `mobile` is true.
    #[must_use]
    pub fn render_for_mobile(
        &self,
        mobile: bool,
        action: &str,
        attach_state: bool,
        tile_id_prefix: &str,
        render_item: impl Fn(&GridItem, bool, bool) -> Html,
    ) -> Html {
        let one_column = self.is_one_column_for_mobile(mobile);
        let compact_class = match self.compact {
            GridCompact::Vertical => "grid-compact-vertical",
            GridCompact::Horizontal => "grid-compact-horizontal",
            GridCompact::Free => "grid-compact-free",
        };
        let mut canvas_classes = format!(
            "{GRID_CANVAS_CLASS} grid-cols-{} grid-rowh-{} grid-gap-{} {compact_class}",
            self.columns.get(),
            self.row_height,
            self.gap
        );
        if self.prevent_collision {
            canvas_classes.push(' ');
            canvas_classes.push_str("grid-prevent-collision");
        }
        if one_column {
            canvas_classes.push(' ');
            canvas_classes.push_str("grid-one-column");
        }
        if self.editable {
            canvas_classes.push(' ');
            canvas_classes.push_str("grid-editable");
        }
        let mut view = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.id.clone().into()),
                ("class".into(), canvas_classes.into()),
                ("ewe:on:change".into(), action.to_owned().into()),
            ],
            attach_state,
        );
        for item in &self.items {
            let selected = self.selected.as_deref() == Some(item.id.as_ref());
            let show_resize = self.editable && !one_column && !item.pinned;
            let dom_id = format!("{tile_id_prefix}{}", item.id);
            let mut tile_classes = format!(
                "{GRID_TILE_CLASS} grid-item-{} grid-x-{} grid-y-{} grid-w-{} grid-h-{} grid-minw-{} grid-minh-{}",
                item.id, item.x, item.y, item.w, item.h, item.min_w, item.min_h
            );
            if let Some(max_w) = item.max_w {
                let _ = write!(tile_classes, " grid-maxw-{max_w}");
            }
            if let Some(max_h) = item.max_h {
                let _ = write!(tile_classes, " grid-maxh-{max_h}");
            }
            if item.pinned {
                tile_classes.push_str(" grid-pinned");
            }
            if selected {
                tile_classes.push_str(" grid-selected");
            }
            if item.drag_from_handle_only {
                tile_classes.push_str(" grid-handle-only");
            } else if self.editable && !one_column && !item.pinned {
                tile_classes.push(' ');
                tile_classes.push_str(GRID_TILE_DRAG_CLASS);
            }
            let mut tile = Html::view_element(
                "Stack",
                vec![
                    ("id".into(), dom_id.clone().into()),
                    ("class".into(), tile_classes.into()),
                    ("a11y_label".into(), item.id.clone().into()),
                ],
                false,
            );
            tile.children.push(render_item(item, selected, show_resize));
            if show_resize {
                tile.children.push(Html::view_element(
                    "Stack",
                    vec![
                        ("id".into(), format!("{dom_id}-resize").into()),
                        ("class".into(), GRID_TILE_RESIZE_CLASS.into()),
                    ],
                    false,
                ));
            }
            view.children.push(tile);
        }
        view
    }
}

/// Helper class for a draggable card header in `GridBoard` handle-only mode.
#[must_use]
pub const fn grid_tile_handle_class() -> &'static str {
    GRID_TILE_HANDLE_CLASS
}

fn grid_normalize(items: &mut [GridItem], columns: usize, compact: GridCompact) {
    let columns = columns.max(1);
    for item in items.iter_mut() {
        let max_w = item.max_w.unwrap_or(usize::MAX).max(1);
        let max_h = item.max_h.unwrap_or(usize::MAX).max(1);
        item.w = item.w.clamp(item.min_w.min(max_w), max_w).clamp(1, columns);
        item.h = item.h.clamp(item.min_h.min(max_h), max_h).max(1);
        if item.col_end() > columns {
            item.x = columns - item.w;
        }
    }
    let pinned: Vec<usize> = grid_sorted_indices(items, compact)
        .into_iter()
        .filter(|&ix| items[ix].pinned)
        .collect();
    for (n, &ix) in pinned.iter().enumerate() {
        while let Some(other) = grid_first_collision(items, &pinned[..n], items[ix].rect(), ix) {
            items[ix].y = items[other].row_end();
        }
    }
    grid_settle(items, columns, compact, None);
}

fn grid_settle(
    items: &mut [GridItem],
    columns: usize,
    compact: GridCompact,
    priority: Option<usize>,
) {
    if compact != GridCompact::Free {
        grid_compact(items, columns, compact);
        return;
    }
    let mut placed: Vec<usize> = (0..items.len()).filter(|&ix| items[ix].pinned).collect();
    if let Some(priority) = priority.filter(|&ix| !items[ix].pinned) {
        placed.push(priority);
    }
    for ix in grid_sorted_indices(items, GridCompact::Free) {
        if placed.contains(&ix) {
            continue;
        }
        while let Some(other) = grid_first_collision(items, &placed, items[ix].rect(), ix) {
            items[ix].y = items[other].row_end();
        }
        placed.push(ix);
    }
}

fn grid_compact(items: &mut [GridItem], columns: usize, compact: GridCompact) {
    if compact == GridCompact::Free {
        return;
    }
    let columns = columns.max(1);
    let mut placed: Vec<usize> = (0..items.len()).filter(|&ix| items[ix].pinned).collect();
    for ix in grid_sorted_indices(items, compact) {
        if items[ix].pinned {
            continue;
        }
        grid_compact_item(items, &placed, ix, compact, columns);
        placed.push(ix);
    }
}

fn grid_compact_item(
    items: &mut [GridItem],
    placed: &[usize],
    ix: usize,
    compact: GridCompact,
    columns: usize,
) {
    match compact {
        GridCompact::Vertical => {
            let floor = placed
                .iter()
                .map(|&p| items[p].row_end())
                .max()
                .unwrap_or(0);
            items[ix].y = items[ix].y.min(floor);
            loop {
                while items[ix].y > 0 {
                    let mut probe = items[ix].rect();
                    probe.y -= 1;
                    if grid_first_collision(items, placed, probe, ix).is_some() {
                        break;
                    }
                    items[ix].y -= 1;
                }
                match grid_first_collision(items, placed, items[ix].rect(), ix) {
                    Some(other) => items[ix].y = items[other].row_end(),
                    None => break,
                }
            }
        }
        GridCompact::Horizontal => loop {
            while items[ix].x > 0 {
                let mut probe = items[ix].rect();
                probe.x -= 1;
                if grid_first_collision(items, placed, probe, ix).is_some() {
                    break;
                }
                items[ix].x -= 1;
            }
            if items[ix].col_end() > columns {
                items[ix].x = 0;
                items[ix].y += 1;
                continue;
            }
            match grid_first_collision(items, placed, items[ix].rect(), ix) {
                Some(other) => {
                    items[ix].x = items[other].col_end();
                    if items[ix].col_end() > columns {
                        items[ix].x = 0;
                        items[ix].y += 1;
                    }
                }
                None => break,
            }
        },
        GridCompact::Free => {}
    }
}

struct GridPush {
    compact: GridCompact,
    moved: Vec<bool>,
}

impl GridPush {
    fn new(compact: GridCompact, len: usize) -> Self {
        Self {
            compact,
            moved: vec![false; len],
        }
    }

    fn move_element(
        &mut self,
        items: &mut [GridItem],
        ix: usize,
        x: Option<usize>,
        y: Option<usize>,
        user_action: bool,
    ) {
        if items[ix].pinned {
            return;
        }
        let (old_x, old_y) = (items[ix].x, items[ix].y);
        let x = x.unwrap_or(old_x);
        let y = y.unwrap_or(old_y);
        if (x, y) == (old_x, old_y) {
            return;
        }
        items[ix].x = x;
        items[ix].y = y;
        self.moved[ix] = true;

        let mut order = grid_sorted_indices(items, self.compact);
        let moving_back = match self.compact {
            GridCompact::Horizontal => old_x >= x,
            GridCompact::Vertical | GridCompact::Free => old_y >= y,
        };
        if moving_back {
            order.reverse();
        }

        for other in grid_collisions(items, order, ix) {
            if self.moved[other] {
                continue;
            }
            if items[other].pinned {
                self.away(items, other, ix, user_action);
            } else {
                self.away(items, ix, other, user_action);
            }
        }
    }

    fn away(&mut self, items: &mut [GridItem], obstacle: usize, mover: usize, user_action: bool) {
        let horizontal = self.compact == GridCompact::Horizontal;
        if user_action {
            let (o, m) = (&items[obstacle], &items[mover]);
            let probe = GridRect {
                x: if horizontal {
                    o.x.saturating_sub(m.w)
                } else {
                    m.x
                },
                y: if horizontal {
                    m.y
                } else {
                    o.y.saturating_sub(m.h)
                },
                w: m.w,
                h: m.h,
            };
            let blocker = (0..items.len()).find(|&other| {
                other != mover && other != obstacle && probe.overlaps(&items[other].rect())
            });
            let obstacle_rect = items[obstacle].rect();
            if blocker.is_none() && !probe.overlaps(&obstacle_rect) {
                let (x, y) = if horizontal {
                    (Some(probe.x), None)
                } else {
                    (None, Some(probe.y))
                };
                self.move_element(items, mover, x, y, false);
                return;
            }
        }

        let (x, y) = if horizontal {
            (Some(items[obstacle].col_end()), None)
        } else {
            (None, Some(items[obstacle].row_end()))
        };
        self.move_element(items, mover, x, y, false);
    }
}

fn grid_sorted_indices(items: &[GridItem], compact: GridCompact) -> Vec<usize> {
    let mut order: Vec<usize> = (0..items.len()).collect();
    match compact {
        GridCompact::Horizontal => order.sort_by_key(|&ix| (items[ix].x, items[ix].y)),
        GridCompact::Vertical | GridCompact::Free => {
            order.sort_by_key(|&ix| (items[ix].y, items[ix].x));
        }
    }
    order
}

fn grid_first_collision(
    items: &[GridItem],
    among: &[usize],
    rect: GridRect,
    skip: usize,
) -> Option<usize> {
    among
        .iter()
        .copied()
        .find(|&other| other != skip && rect.overlaps(&items[other].rect()))
}

fn grid_any_collision(items: &[GridItem], rect: GridRect, skip: usize) -> bool {
    items
        .iter()
        .enumerate()
        .any(|(other, item)| other != skip && rect.overlaps(&item.rect()))
}

fn grid_collisions(items: &[GridItem], order: Vec<usize>, ix: usize) -> Vec<usize> {
    let rect = items[ix].rect();
    order
        .into_iter()
        .filter(|&other| other != ix && rect.overlaps(&items[other].rect()))
        .collect()
}

/// Axis of a multi-pane `ResizableGroup`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResizableAxis {
    /// Arrange panes side by side with vertical dividers.
    Horizontal,
    /// Stack panes top to bottom with horizontal dividers.
    Vertical,
}

/// One pane inside a `ResizableGroup`.
#[derive(Clone, Debug)]
pub struct ResizablePanel {
    /// Stable pane element ID.
    pub id: Cow<'static, str>,
    /// Optional bounded pixel size (`None` = flex-grow absorbing pane).
    pub size: Option<u32>,
    /// Inclusive bounds when `size` is `Some`.
    pub bounds: Option<(u32, u32)>,
    /// Whether the pane resists shrinking (`flex-shrink: 0`).
    pub fixed: bool,
    /// Whether the pane is currently visible.
    pub visible: bool,
    /// Extra utility classes for the pane container.
    pub classes: Cow<'static, str>,
}

impl ResizablePanel {
    /// Create a bounded sized pane.
    #[must_use]
    pub fn bounded(id: impl Into<Cow<'static, str>>, min: u32, max: u32, size: u32) -> Self {
        let low = min.min(max);
        let high = min.max(max);
        Self {
            id: id.into(),
            size: Some(size.clamp(low, high)),
            bounds: Some((low, high)),
            fixed: true,
            visible: true,
            classes: Cow::Borrowed(""),
        }
    }

    /// Create a flexible absorbing pane without a fixed dimension.
    #[must_use]
    pub fn grow(id: impl Into<Cow<'static, str>>) -> Self {
        Self {
            id: id.into(),
            size: None,
            bounds: None,
            fixed: false,
            visible: true,
            classes: Cow::Borrowed(""),
        }
    }

    /// Set whether this pane is fixed (`flex-shrink: 0`).
    #[must_use]
    pub const fn with_fixed(mut self, fixed: bool) -> Self {
        self.fixed = fixed;
        self
    }

    /// Set whether this pane is visible.
    #[must_use]
    pub const fn with_visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// Set extra utility classes on the pane container.
    #[must_use]
    pub fn with_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.classes = classes.into();
        self
    }

    /// Clamp and apply a requested size if this pane is bounded.
    pub fn set_size(&mut self, requested: u32) -> bool {
        let (Some(current), Some((min, max))) = (self.size, self.bounds) else {
            return false;
        };
        let next = requested.clamp(min, max);
        let changed = current != next;
        self.size = Some(next);
        changed
    }
}

/// Multi-pane resizable container with automatic dividers between visible panes.
#[derive(Clone, Debug)]
pub struct ResizableGroup {
    name: Cow<'static, str>,
    axis: ResizableAxis,
    classes: Cow<'static, str>,
    hidden_dividers: bool,
    mobile: bool,
}

impl ResizableGroup {
    /// Create a resizable group along the given axis.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, axis: ResizableAxis) -> Self {
        Self {
            name: name.into(),
            axis,
            classes: Cow::Borrowed("resizable"),
            hidden_dividers: false,
            mobile: false,
        }
    }

    /// Append utility classes onto the group container.
    #[must_use]
    pub fn with_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.classes = classes.into();
        self
    }

    /// Hide the visible 1-pixel divider rule while preserving the 9-pixel pointer band.
    #[must_use]
    pub const fn with_hidden_dividers(mut self, hidden: bool) -> Self {
        self.hidden_dividers = hidden;
        self
    }

    /// Stack horizontal panes vertically on compact mobile viewports.
    #[must_use]
    pub const fn with_mobile(mut self, mobile: bool) -> Self {
        self.mobile = mobile;
        self
    }

    /// Render visible panes with explicit dividers targeting either the leading or trailing pane.
    #[must_use]
    pub fn render_with_dividers(
        &self,
        panels: Vec<(ResizablePanel, Html)>,
        dividers: Vec<ResizableDividerSpec>,
    ) -> Html {
        let stacked_for_mobile = self.mobile && self.axis == ResizableAxis::Horizontal;
        let effective_axis = if stacked_for_mobile {
            ResizableAxis::Vertical
        } else {
            self.axis
        };
        let direction = match effective_axis {
            ResizableAxis::Horizontal => "horizontal",
            ResizableAxis::Vertical => "vertical",
        };
        let dimension = match effective_axis {
            ResizableAxis::Horizontal => "width",
            ResizableAxis::Vertical => "height",
        };
        let mut view = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("class".into(), self.classes.clone().into()),
                ("axis".into(), direction.into()),
            ],
            false,
        );
        let visible: Vec<_> = panels
            .into_iter()
            .filter(|(panel, _)| panel.visible)
            .collect();
        let count = visible.len();
        let mut div_iter = dividers.into_iter();
        for (index, (panel, body)) in visible.into_iter().enumerate() {
            let mut classes = String::from(RESIZABLE_PANE_CLASS);
            if panel.fixed {
                classes.push(' ');
                classes.push_str(RESIZABLE_FIXED_PANE_CLASS);
            }
            if !panel.classes.is_empty() {
                classes.push(' ');
                classes.push_str(&panel.classes);
            }
            let mut attrs = vec![
                ("id".into(), panel.id.clone().into()),
                ("class".into(), classes.into()),
            ];
            if !stacked_for_mobile {
                if let Some(px) = panel.size {
                    attrs.push((dimension.into(), px.to_string().into()));
                }
            }
            let mut pane = Html::view_element("Stack", attrs, false);
            pane.children.push(body);
            view.children.push(pane);

            if index + 1 < count {
                if let Some(spec) = div_iter.next() {
                    if let Some(range) =
                        SliderRange::including_fixed(spec.min, spec.max, NonZeroU32::MIN)
                    {
                        let _ = spec.attach_state;
                        let slider = Slider::new(spec.id, spec.label, range, spec.action);
                        let mut control = slider
                            .render(spec.value.clamp(spec.min, spec.max), spec.min != spec.max);
                        let axis_class = match effective_axis {
                            ResizableAxis::Horizontal => SPLITTER_HORIZONTAL_CLASS,
                            ResizableAxis::Vertical => SPLITTER_VERTICAL_CLASS,
                        };
                        let mut div_classes =
                            format!("{axis_class} {SPLITTER_TARGET_PREFIX}{}", spec.target_pane);
                        if spec.reverse {
                            div_classes.push(' ');
                            div_classes.push_str(SPLITTER_REVERSE_CLASS);
                        }
                        if self.hidden_dividers {
                            div_classes.push(' ');
                            div_classes.push_str(SPLITTER_HIDDEN_CLASS);
                        }
                        control
                            .attributes
                            .push(("class".into(), div_classes.into()));
                        view.children.push(control);
                    }
                }
            }
        }
        view
    }
}

/// Specification for one divider in `ResizableGroup::render_with_dividers`.
#[derive(Clone, Debug)]
pub struct ResizableDividerSpec {
    /// Stable divider element ID.
    pub id: Cow<'static, str>,
    /// Accessible label for the splitter.
    pub label: Cow<'static, str>,
    /// Target pane ID resized by this divider.
    pub target_pane: Cow<'static, str>,
    /// Registered resize action.
    pub action: Cow<'static, str>,
    /// Attach signed view state to the slider action.
    pub attach_state: bool,
    /// Minimum pixel extent of the target pane.
    pub min: u32,
    /// Maximum pixel extent of the target pane.
    pub max: u32,
    /// Current pixel extent of the target pane.
    pub value: u32,
    /// True when the target pane follows the divider (right/bottom edge).
    pub reverse: bool,
}

/// Introductory content with a stable page and scroll target.
#[derive(Clone, Debug)]
pub struct Welcome {
    name: Cow<'static, str>,
    scroll_name: Cow<'static, str>,
    classes: Cow<'static, str>,
    scroll_classes: Cow<'static, str>,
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
            classes: Cow::Borrowed(""),
            scroll_classes: Cow::Borrowed(""),
        }
    }

    /// Append utility classes to the outer `Welcome` stack.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.classes = classes.into();
        self
    }

    /// Append utility classes to the inner scrollable document container.
    #[must_use]
    pub fn with_scroll_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.scroll_classes = classes.into();
        self
    }

    /// Render the introduction in the named scroll region.
    #[must_use]
    pub fn render(&self, introduction: Html) -> Html {
        let scroll_classes = if self.scroll_classes.is_empty() {
            Cow::Borrowed("welcome-document")
        } else {
            Cow::Owned(format!("welcome-document {}", self.scroll_classes))
        };
        let mut scroll = Html::view_element(
            "Scroll",
            vec![
                ("id".into(), self.scroll_name.clone().into()),
                ("class".into(), scroll_classes.into()),
            ],
            false,
        );
        scroll.children.push(introduction);
        let page_classes = if self.classes.is_empty() {
            Cow::Borrowed("welcome")
        } else {
            Cow::Owned(format!("welcome {}", self.classes))
        };
        let mut page = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("class".into(), page_classes.into()),
            ],
            false,
        );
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
    icon: Option<Html>,
}

impl NavigationTab {
    /// Associate the stable selection key with a tab control.
    #[must_use]
    pub fn new(key: impl Into<Cow<'static, str>>, control: Tab) -> Self {
        Self {
            key: key.into(),
            control,
            enabled: true,
            icon: None,
        }
    }

    /// Set whether this item can request selection.
    #[must_use]
    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Set the passive icon shown when the route uses a compact sidebar.
    #[must_use]
    pub fn with_icon(mut self, icon: Html) -> Self {
        self.icon = Some(icon);
        self
    }

    fn render(&self, selected: &str) -> Html {
        self.control
            .render_enabled(self.key.clone(), self.key == selected, self.enabled)
    }

    fn render_compact_with_tooltip(
        &self,
        selected: &str,
        tooltip_placement: Option<TooltipPlacement>,
    ) -> Html {
        let icon = self.icon.clone().unwrap_or_else(|| {
            let initial = self
                .control
                .title()
                .chars()
                .find(|c| c.is_alphanumeric())
                .map_or_else(|| "▪".into(), |c| c.to_uppercase().collect::<String>());
            sidebar_symbol(initial.into())
        });
        let button = self.control.render_compact(
            self.key.clone().into(),
            self.key == selected,
            self.enabled,
            icon,
        );
        if let Some(placement) = tooltip_placement {
            Tooltip::new(
                format!("sidebar-tooltip-{}", self.key),
                self.control.title().to_owned(),
            )
            .with_desktop_trigger()
            .with_placement(placement)
            .render(Some(button))
        } else {
            button
        }
    }
}

/// A named tab strip whose overflow preserves keys and selection.
#[derive(Clone, Debug)]
pub struct Tabs {
    name: Cow<'static, str>,
    selected: Cow<'static, str>,
    strip_classes: Cow<'static, str>,
}

impl Tabs {
    /// Set the tab list name and initially selected key.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, selected: impl Into<Cow<'static, str>>) -> Self {
        Self {
            name: name.into(),
            selected: selected.into(),
            strip_classes: Cow::Borrowed(""),
        }
    }

    /// Append caller-owned utility classes to the rendered tab strip container.
    #[must_use]
    pub fn with_strip_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.strip_classes = classes.into();
        self
    }

    /// Select an available tab and report whether it changed.
    pub fn select(&mut self, tabs: &[NavigationTab], requested: &str) -> bool {
        if self.selected == requested {
            return false;
        }
        let Some(tab) = tabs.iter().find(|tab| tab.key == requested && tab.enabled) else {
            return false;
        };
        self.selected.clone_from(&tab.key);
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
        self.render_choices(tabs, visible_limit, overflow, false)
    }

    /// Show all choices in the wide desktop strip and use More in a narrow viewport.
    /// The narrow strip keeps the caller's visible limit and the original named actions.
    #[must_use]
    pub fn render_responsive(
        &self,
        tabs: &[NavigationTab],
        narrow_limit: usize,
        overflow: (&Button, bool),
    ) -> Html {
        self.render_choices(tabs, narrow_limit, Some(overflow), true)
    }

    /// Add a menu with every choice. The menu and strip use the same selection keys.
    /// Each menu entry uses the caller's prefix and the original key as its name.
    #[must_use]
    pub fn render_with_menu(
        &self,
        tabs: &[NavigationTab],
        narrow_limit: usize,
        more: (&Button, bool),
        prefix: &str,
    ) -> Html {
        let mut view =
            self.render_responsive(tabs, narrow_limit.min(tabs.len().saturating_sub(1)), more);
        if !tabs.is_empty() {
            let mut body = Html::view_element("Stack", Vec::new(), false);
            body.children.extend(tabs.iter().map(|tab| {
                tab.control.menu_choice(
                    alloc::format!("{prefix}{}", tab.key),
                    tab.key.clone(),
                    tab.key == self.selected,
                    tab.enabled,
                )
            }));
            let mut popover = Popover::new(alloc::format!("{}-menu", self.name), "Tabs")
                .with_utility_classes("menu-entries");
            popover.open();
            if let Some(mut menu) = popover.render(body) {
                if let Some(inner) = menu.children.pop() {
                    menu.children = inner.children;
                }
                view.children.push(menu);
            }
        }
        view
    }

    fn render_choices(
        &self,
        tabs: &[NavigationTab],
        visible_limit: usize,
        overflow: Option<(&Button, bool)>,
        responsive: bool,
    ) -> Html {
        let (visible, remaining) = tabs.split_at(visible_limit.min(tabs.len()));
        let strip_class: Cow<'static, str> = if self.strip_classes.is_empty() {
            Cow::Borrowed("tabs-strip")
        } else {
            alloc::format!("tabs-strip {}", self.strip_classes).into()
        };
        let mut strip = Html::view_element(
            "SegmentedControl",
            vec![
                ("axis".into(), "horizontal".into()),
                ("class".into(), strip_class.into()),
            ],
            false,
        );
        strip
            .children
            .extend(visible.iter().map(|tab| tab.render(&self.selected)));
        let mut view = node("Stack", self.name.clone(), "tabs");
        if responsive {
            view.attributes
                .retain(|(name, _)| name.name() != Some("class"));
            view.attributes.push((
                "class".into(),
                alloc::format!("tabs {RESPONSIVE_TABS_CLASS}").into(),
            ));
        }
        view.children.push(strip);
        if !remaining.is_empty() {
            if let Some((trigger, open)) = overflow {
                let trigger = trigger.clone().with_selected(open);
                let trigger = if responsive {
                    trigger.append_class("tabs-responsive-more")
                } else {
                    trigger
                };
                view.children.push(trigger.render(true));
                if open || responsive {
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

/// Which horizontal edge of the workspace a sidebar sits on.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SidebarSide {
    /// Place the sidebar on the start edge.
    #[default]
    Left,
    /// Place the sidebar on the end edge.
    Right,
}

impl SidebarSide {
    /// Return true when the sidebar sits on the end edge.
    #[must_use]
    pub const fn is_right(self) -> bool {
        matches!(self, Self::Right)
    }

    const fn tooltip_placement(self) -> TooltipPlacement {
        match self {
            Self::Left => TooltipPlacement::RightCenter,
            Self::Right => TooltipPlacement::LeftCenter,
        }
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

/// A route or nested group in a sidebar.
#[derive(Clone, Debug)]
pub enum SidebarEntry {
    /// An individual named route.
    Route(NavigationTab),
    /// A named group with its own entries.
    Group(SidebarGroup),
}

/// A named set of related sidebar entries.
#[derive(Clone, Debug)]
pub struct SidebarGroup {
    name: Cow<'static, str>,
    label: HtmlText,
    entries: Vec<SidebarEntry>,
    header: Option<Html>,
    footer: Option<Html>,
    entries_classes: Option<Cow<'static, str>>,
    entries_leading: Option<Html>,
}

impl SidebarGroup {
    /// Set the group's name, label, and ordered entries.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        entries: Vec<SidebarEntry>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            entries,
            header: None,
            footer: None,
            entries_classes: None,
            entries_leading: None,
        }
    }

    /// Replace the group heading with controls that appear only in the expanded sidebar.
    #[must_use]
    pub fn with_header(mut self, header: Html) -> Self {
        self.header = Some(header);
        self
    }

    /// Place controls after the group entries only in the expanded sidebar.
    #[must_use]
    pub fn with_footer(mut self, footer: Html) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Wrap expanded entries in a styled container, such as a bordered submenu list.
    #[must_use]
    pub fn with_entries_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.entries_classes = Some(classes.into());
        self
    }

    /// Insert a leading control inside the expanded entries container.
    #[must_use]
    pub fn with_entries_leading(mut self, leading: Html) -> Self {
        self.entries_leading = Some(leading);
        self
    }

    fn render(
        &self,
        selected: &str,
        compact: bool,
        tooltip_placement: Option<TooltipPlacement>,
    ) -> Html {
        let classes = if compact {
            "sidebar-group"
        } else {
            "sidebar-group sidebar-group-expanded"
        };
        let mut group = node("Stack", self.name.clone(), classes);
        group
            .attributes
            .push(("a11y_label".into(), self.label.clone()));
        if !compact {
            let heading = self.header.clone().unwrap_or_else(|| {
                let mut heading = Html::view_element("Text", vec![], false);
                heading.children.push(Html {
                    text: Some(self.label.clone()),
                    ..Html::new()
                });
                heading
            });
            group.children.push(heading);
        }
        let rendered_entries: Vec<Html> = self
            .entries
            .iter()
            .map(|entry| entry.render(selected, compact, tooltip_placement))
            .collect();
        if let (false, Some(entries_classes)) = (compact, self.entries_classes.as_ref()) {
            if self.entries_leading.is_some() || !rendered_entries.is_empty() {
                let mut container = Html::view_element(
                    "Stack",
                    vec![("class".into(), entries_classes.clone().into())],
                    false,
                );
                container.children.extend(self.entries_leading.clone());
                container.children.extend(rendered_entries);
                group.children.push(container);
            }
        } else {
            if !compact {
                group.children.extend(self.entries_leading.clone());
            }
            group.children.extend(rendered_entries);
        }
        if !compact {
            group.children.extend(self.footer.clone());
        }
        group
    }
}

impl SidebarEntry {
    fn render(
        &self,
        selected: &str,
        compact: bool,
        tooltip_placement: Option<TooltipPlacement>,
    ) -> Html {
        match self {
            Self::Route(route) if compact => {
                route.render_compact_with_tooltip(selected, tooltip_placement)
            }
            Self::Route(route) => route.render(selected),
            Self::Group(group) => group.render(selected, compact, tooltip_placement),
        }
    }
}

/// A named sidebar with a reachable trigger and persistent route keys.
#[derive(Clone, Debug)]
pub struct Sidebar {
    name: Cow<'static, str>,
    toggle: Button,
    mode: SidebarMode,
    side: SidebarSide,
    external_toggle: bool,
    compact_header: Option<Html>,
    compact_footer: Option<Html>,
    body_classes: Option<Cow<'static, str>>,
    compact_tooltips: bool,
    drawer_close: Option<Button>,
    drawer_classes: Option<Cow<'static, str>>,
    drawer_label: Option<HtmlText>,
}

impl Sidebar {
    /// Set the sidebar name, collapse behavior and trigger.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, mode: SidebarMode, toggle: Button) -> Self {
        Self {
            name: name.into(),
            toggle,
            mode,
            side: SidebarSide::Left,
            external_toggle: false,
            compact_header: None,
            compact_footer: None,
            body_classes: None,
            compact_tooltips: false,
            drawer_close: None,
            drawer_classes: None,
            drawer_label: None,
        }
    }

    /// Set which edge of the workspace the sidebar sits on.
    #[must_use]
    pub const fn with_side(mut self, side: SidebarSide) -> Self {
        self.side = side;
        self
    }

    /// Omit the embedded toggle button when the caller renders the toggle in an external bar.
    #[must_use]
    pub const fn with_external_toggle(mut self) -> Self {
        self.external_toggle = true;
        self
    }

    /// Set an icon-only header shown while the sidebar is collapsed in compact mode.
    #[must_use]
    pub fn with_compact_header(mut self, header: Html) -> Self {
        self.compact_header = Some(header);
        self
    }

    /// Set an icon-only footer shown while the sidebar is collapsed in compact mode.
    #[must_use]
    pub fn with_compact_footer(mut self, footer: Html) -> Self {
        self.compact_footer = Some(footer);
        self
    }

    /// Wrap the rendered entries inside a growing body container with the given classes.
    #[must_use]
    pub fn with_body_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.body_classes = Some(classes.into());
        self
    }

    /// Show desktop hover tooltips beside compact icon-only routes.
    #[must_use]
    pub const fn with_compact_tooltips(mut self) -> Self {
        self.compact_tooltips = true;
        self
    }

    /// Set the close button rendered inside the mobile floating drawer header.
    ///
    /// Native Android and iPhone Operating System (iOS) hosts also invoke this
    /// cancel control when the user taps the scrim backdrop.
    #[must_use]
    pub fn with_drawer_close(mut self, close: Button) -> Self {
        self.drawer_close = Some(close);
        self
    }

    /// Add utility classes to the mobile floating drawer `Sheet`.
    #[must_use]
    pub fn with_drawer_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.drawer_classes = Some(classes.into());
        self
    }

    /// Set the accessible label of the mobile floating drawer `Sheet`.
    #[must_use]
    pub fn with_drawer_label(mut self, label: impl Into<HtmlText>) -> Self {
        self.drawer_label = Some(label.into());
        self
    }

    /// Render the leading hamburger toggle button for a mobile top app bar.
    #[must_use]
    pub fn render_mobile_toggle(&self, open: bool) -> Html {
        self.toggle
            .clone()
            .with_selected(open)
            .render_with_content(sidebar_symbol("☰".into()), true)
    }

    /// Render a full-width mobile page with a floating edge drawer `Sheet` over a scrim.
    ///
    /// The page `content` always stays mounted at full width behind the drawer.
    /// When `open` is true, the sidebar floats in from `self.side` inside a native
    /// edge `Sheet` (`SheetEdge::Left` or `SheetEdge::Right`) with a translucent
    /// scrim backdrop and a cancel control that dismisses the drawer.
    #[must_use]
    pub fn render_mobile_drawer(
        &self,
        open: bool,
        selected: &str,
        entries: &[SidebarEntry],
        header: Option<Html>,
        footer: Option<Html>,
        content: Html,
    ) -> Html {
        let workspace_id = Cow::Owned(format!("{}-mobile-workspace", self.name));
        let mut workspace = node("Stack", workspace_id, "sidebar-mobile-workspace");
        workspace.attributes.push(("spacing".into(), "0".into()));
        workspace.children.push(content);

        if open {
            let edge = match self.side {
                SidebarSide::Left => SheetEdge::Left,
                SidebarSide::Right => SheetEdge::Right,
            };
            let drawer_id = format!("{}-drawer", self.name);
            let drawer_label = self
                .drawer_label
                .clone()
                .unwrap_or_else(|| "Navigation".into());
            let drawer_classes = match self.drawer_classes.as_ref() {
                Some(extra) if !extra.is_empty() => format!("sidebar-mobile-drawer {extra}"),
                _ => "sidebar-mobile-drawer".to_string(),
            };
            let mut sheet = Sheet::new(drawer_id, drawer_label, edge)
                .with_overlay(true)
                .with_overlay_closable(true)
                .with_utility_classes(drawer_classes);
            sheet.open();

            let mut drawer_body = node(
                "Stack",
                Cow::Owned(format!("{}-drawer-content", self.name)),
                "sidebar-mobile-drawer-content",
            );
            drawer_body.attributes.push(("spacing".into(), "8".into()));

            let close_control = self
                .drawer_close
                .clone()
                .unwrap_or_else(|| {
                    Button::passive(format!("{}-drawer-close", self.name), "Close sidebar")
                })
                .as_cancel()
                .append_class("kit-sheet-close-button")
                .render_with_content(sidebar_symbol("×".into()), true);

            let mut top_row = Html::view_element(
                "Stack",
                vec![
                    ("class".into(), "sidebar-drawer-header kit-sidebar-drawer-header".into()),
                    ("axis".into(), "horizontal".into()),
                    ("align".into(), "center".into()),
                    ("spacing".into(), "8".into()),
                ],
                false,
            );
            if let Some(header_node) = header {
                top_row.children.push(header_node);
            }
            top_row.children.push(close_control);
            drawer_body.children.push(top_row);

            let rendered_entries: Vec<Html> = entries
                .iter()
                .map(|entry| entry.render(selected, false, None))
                .collect();
            if let Some(body_classes) = self.body_classes.as_ref() {
                let mut body = Html::view_element(
                    "Stack",
                    vec![(
                        "class".into(),
                        format!("sidebar-body {body_classes}").into(),
                    )],
                    false,
                );
                body.children = rendered_entries;
                drawer_body.children.push(body);
            } else {
                drawer_body.children.extend(rendered_entries);
            }
            if let Some(footer_node) = footer {
                drawer_body.children.push(footer_node);
            }

            if let Some(sheet_view) = sheet.render(drawer_body) {
                workspace.children.push(sheet_view);
            }
        }

        workspace
    }

    /// Render the routes that remain available in the current mode.
    #[must_use]
    pub fn render(&self, collapsed: bool, selected: &str, routes: &[NavigationTab]) -> Html {
        let mut view = self.frame(collapsed);
        let tooltip_placement = self
            .compact_tooltips
            .then_some(self.side.tooltip_placement());
        if collapsed && self.mode == SidebarMode::Compact {
            view.children.extend(
                routes
                    .iter()
                    .map(|route| route.render_compact_with_tooltip(selected, tooltip_placement)),
            );
        } else if !collapsed || self.mode != SidebarMode::Offcanvas {
            view.children
                .extend(routes.iter().map(|route| route.render(selected)));
        }
        view
    }

    /// Render named route groups and optional slots around the expanded navigation.
    #[must_use]
    pub fn render_grouped(
        &self,
        collapsed: bool,
        selected: &str,
        entries: &[SidebarEntry],
        header: Option<Html>,
        footer: Option<Html>,
    ) -> Html {
        let mut view = self.frame(collapsed);
        if collapsed && self.mode == SidebarMode::Offcanvas {
            return view;
        }
        let compact = collapsed && self.mode == SidebarMode::Compact;
        let tooltip_placement =
            (compact && self.compact_tooltips).then_some(self.side.tooltip_placement());
        if compact {
            view.children.extend(self.compact_header.clone());
        } else {
            view.children.extend(header);
        }
        let rendered_entries: Vec<Html> = entries
            .iter()
            .map(|entry| entry.render(selected, compact, tooltip_placement))
            .collect();
        if let Some(body_classes) = self.body_classes.as_ref() {
            let mut body = Html::view_element(
                "Stack",
                vec![(
                    "class".into(),
                    format!("sidebar-body {body_classes}").into(),
                )],
                false,
            );
            body.children = rendered_entries;
            view.children.push(body);
        } else {
            view.children.extend(rendered_entries);
        }
        if compact {
            view.children.extend(self.compact_footer.clone());
        } else {
            view.children.extend(footer);
        }
        view
    }

    fn frame(&self, collapsed: bool) -> Html {
        let classes = match (collapsed, self.mode, self.side) {
            (true, SidebarMode::Compact, SidebarSide::Left) => {
                "sidebar sidebar-compact sidebar-left"
            }
            (true, SidebarMode::Compact, SidebarSide::Right) => {
                "sidebar sidebar-compact sidebar-right"
            }
            (true, SidebarMode::Offcanvas, SidebarSide::Left) => {
                "sidebar sidebar-offcanvas sidebar-left"
            }
            (true, SidebarMode::Offcanvas, SidebarSide::Right) => {
                "sidebar sidebar-offcanvas sidebar-right"
            }
            (_, _, SidebarSide::Left) => "sidebar sidebar-left",
            (_, _, SidebarSide::Right) => "sidebar sidebar-right",
        };
        let mut view = node("Stack", self.name.clone(), classes);
        if self.mode != SidebarMode::Fixed && !self.external_toggle {
            let toggle = self.toggle.clone().with_selected(!collapsed);
            view.children.push(if collapsed {
                toggle.render_with_content(sidebar_symbol("☰".into()), true)
            } else {
                toggle.render(true)
            });
        }
        view
    }
}

fn sidebar_symbol(symbol: HtmlText) -> Html {
    let mut glyph = Html::view_element(
        "Text",
        vec![("class".into(), "sidebar-symbol".into())],
        false,
    );
    glyph.children.push(Html {
        text: Some(symbol),
        ..Html::new()
    });
    glyph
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

/// A view that restores its named focus and scroll position when it returns.
#[derive(Clone, Debug)]
pub struct RememberedView(Cow<'static, str>);

impl RememberedView {
    /// Give this view a stable name that differs from each other remembered view.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>) -> Self {
        Self(name.into())
    }

    /// Group named controls and scroll regions such as `Scrollbar` under this view.
    /// Keep filter and form values in application state.
    #[must_use]
    pub fn render(&self, content: Html) -> Html {
        let mut view = node("Stack", self.0.clone(), REMEMBERED_VIEW_CLASS);
        view.children.push(content);
        view
    }
}

/// A named title bar heading rendered as a `NavigationTitle` wire element.
#[derive(Clone, Debug)]
pub struct NavigationTitle {
    name: Cow<'static, str>,
    title: HtmlText,
    utility_classes: Option<Cow<'static, str>>,
}

impl NavigationTitle {
    /// Set the heading identifier and visible title text.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, title: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            title: title.into(),
            utility_classes: None,
        }
    }

    /// Add caller-owned utility classes to the heading.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Render the `NavigationTitle` element with its title text.
    #[must_use]
    pub fn render(&self) -> Html {
        let mut attributes = vec![("id".into(), self.name.clone().into())];
        if let Some(classes) = self
            .utility_classes
            .as_ref()
            .filter(|classes| !classes.is_empty())
        {
            attributes.push(("class".into(), classes.clone().into()));
        }
        let mut node = Html::view_element("NavigationTitle", attributes, false);
        let mut text = Html::new();
        text.text = Some(self.title.clone());
        node.children.push(text);
        node
    }
}

/// A scroll region that follows keyboard focus through a long form.
#[derive(Clone, Debug)]
pub struct RevealTabFocus {
    name: Cow<'static, str>,
    classes: Cow<'static, str>,
}

impl RevealTabFocus {
    /// Set the scroll region name.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>) -> Self {
        Self {
            name: name.into(),
            classes: Cow::Borrowed(""),
        }
    }

    /// Append utility classes to the scroll region.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.classes = classes.into();
        self
    }

    /// Preserve the order and names of the renderable fields.
    #[must_use]
    pub fn render(&self, fields: Vec<Html>) -> Html {
        let classes = if self.classes.is_empty() {
            Cow::Borrowed(REVEAL_TAB_FOCUS_CLASS)
        } else {
            Cow::Owned(format!("{REVEAL_TAB_FOCUS_CLASS} {}", self.classes))
        };
        let mut view = Html::view_element(
            "Scroll",
            vec![
                ("id".into(), self.name.clone().into()),
                ("class".into(), classes.into()),
            ],
            false,
        );
        view.children = fields;
        view
    }
}
