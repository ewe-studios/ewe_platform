//! Render the Kit `ThemeColors` gallery with theme selector, category sidebar, and checkerboard swatches.

use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use crate::{
    components::{
        language::{
            checkerboard_surface, color_swatch_surface, AnnouncementPriority, FilteredThemeGroup,
            Label, LiveRegion, ThemeColorCatalog, ThemeColorEntry,
        },
        menus::{Menu, MenuCommand, MenuEntry},
        messages::Clipboard,
        visuals::Icon,
        Button, TextInput,
    },
    stories::explorer::{
        catalog::replace_sample_target,
        document::{input_error, render_context, with_state, Appearance, Document},
        panels::Site,
    },
};

#[derive(Debug, Default)]
pub(in super::super) struct Gallery {
    catalog: ThemeColorCatalog,
    selector_open: bool,
    options_open: bool,
    context_category: Option<String>,
    context_leaf: Option<(String, [u8; 4])>,
    copied_slug: Option<String>,
    copied_value: Option<String>,
}

struct LocalThemeColors;
struct ServerThemeColors;

#[foundation_ui_runtime::view_defaults(name = "explorer_theme_colors_gallery")]
impl RenderPlatform for LocalThemeColors {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The theme colors action queues its update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        handle::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerThemeColors {
    type State = String;
    type Input = String;
    const NAME: &'static str = "explorer_theme_colors_gallery";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The theme colors action queues its update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        handle::<true, _>(ctx, &event.state, &event)
    }
}

pub(in super::super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerThemeColors)
    } else {
        actions.register(LocalThemeColors)
    }
}

fn action<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerThemeColors, String>()
    } else {
        typed_action_reference::<LocalThemeColors, String>()
    }
}

fn refresh_catalog_appearance(ctx: &Context, document: &mut Document) -> ActionResult {
    let is_desktop = ctx
        .get::<foundation_ui_wire::Platform>()
        .is_some_and(|p| *p == foundation_ui_wire::Platform::Desktop);
    if is_desktop && document.mount.is_some() {
        let class = if matches!(document.appearance, Appearance::Inverted) {
            "gallery-shell gallery-opposite"
        } else {
            "gallery-shell"
        };
        let locale = document.locale();
        let shell = foundation_ui_runtime::html! {
            <Stack id="component-catalog" class={class} lang={locale.tag()} dir={locale.direction()}/>
        };
        let render = render_context(ctx, document);
        document
            .mounted_view()?
            .refresh(&render, ctx.receiver(), &shell, &["component-catalog"])?;
    }
    Ok(())
}

fn handle<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "ThemeColors")?;
        if matches!(event.event_name.as_str(), "change" | "submit")
            && site.owns(document, "theme-colors-search", event)
        {
            let gallery = &mut document.panel_state.language.theme_colors_gallery;
            gallery.catalog.set_query(event.input_value.clone());
            gallery.context_category = None;
            gallery.context_leaf = None;
            return replace_sample_target::<SERVER>(
                ctx,
                document,
                "ThemeColors",
                site,
                "theme-colors-panes",
            );
        }
        if event.event_name != "tap" {
            return Err(input_error("Activate a Theme Colors control"));
        }
        if let Some(result) = handle_toolbar_tap::<SERVER, _>(ctx, document, site, event) {
            return result;
        }
        if let Some(result) = handle_tree_tap::<SERVER, _>(ctx, document, site, event) {
            return result;
        }
        if let Some(result) = handle_leaf_tap::<SERVER, _>(ctx, document, site, event) {
            return result;
        }
        handle_copy_tap::<SERVER, _>(ctx, document, site, event)
    })?
}

fn handle_toolbar_tap<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut Document,
    site: Site,
    event: &Interaction<T>,
) -> Option<ActionResult> {
    let value = event.input_value.as_str();
    if value == "selector" && site.owns(document, "theme-colors-selector", event) {
        let gallery = &mut document.panel_state.language.theme_colors_gallery;
        gallery.selector_open = !gallery.selector_open;
        gallery.options_open = false;
        return Some(replace_sample_target::<SERVER>(
            ctx,
            document,
            "ThemeColors",
            site,
            "theme-colors-toolbar",
        ));
    }
    if let Some(theme_id) = value.strip_prefix("preview:") {
        let expected = format!("theme-colors-theme-{theme_id}");
        let owns = site.owns(document, &expected, event);
        let gallery = &mut document.panel_state.language.theme_colors_gallery;
        if !owns || !gallery.catalog.preview_by_id(theme_id) {
            return Some(Err(input_error("Select a registered theme")));
        }
        gallery.selector_open = false;
        gallery.copied_slug = None;
        return Some(site.replace::<SERVER>(ctx, document, "ThemeColors"));
    }
    if value == "set-theme" && site.owns(document, "theme-colors-set", event) {
        let is_dark = {
            let gallery = &mut document.panel_state.language.theme_colors_gallery;
            gallery.catalog.apply_preview();
            gallery.selector_open = false;
            gallery.catalog.active_theme().is_dark
        };
        document.appearance = if is_dark {
            Appearance::Inverted
        } else {
            Appearance::System
        };
        if let Err(err) = refresh_catalog_appearance(ctx, document) {
            return Some(Err(err));
        }
        return Some(replace_sample_target::<SERVER>(
            ctx,
            document,
            "ThemeColors",
            site,
            "theme-colors-toolbar",
        ));
    }
    if value == "options" && site.owns(document, "theme-colors-options", event) {
        let gallery = &mut document.panel_state.language.theme_colors_gallery;
        gallery.options_open = !gallery.options_open;
        gallery.selector_open = false;
        return Some(replace_sample_target::<SERVER>(
            ctx,
            document,
            "ThemeColors",
            site,
            "theme-colors-options-row",
        ));
    }
    if value == "option-inherited"
        && site.owns(document, "theme-colors-option-inherited", event)
    {
        let gallery = &mut document.panel_state.language.theme_colors_gallery;
        gallery.catalog.toggle_inherited_colors();
        gallery.options_open = false;
        return Some(site.replace::<SERVER>(ctx, document, "ThemeColors"));
    }
    if value == "option-expand" && site.owns(document, "theme-colors-option-expand", event) {
        let gallery = &mut document.panel_state.language.theme_colors_gallery;
        let next = !gallery.catalog.expand_all_enabled();
        gallery.catalog.set_expand_all(next);
        gallery.options_open = false;
        return Some(site.replace::<SERVER>(ctx, document, "ThemeColors"));
    }
    None
}

fn handle_tree_tap<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut Document,
    site: Site,
    event: &Interaction<T>,
) -> Option<ActionResult> {
    let value = event.input_value.as_str();
    if let Some(category) = value.strip_prefix("toggle-cat:") {
        let slug = crate::components::language::category_slug(category);
        if !site.owns(document, &format!("theme-colors-cat-{slug}"), event) {
            return Some(Err(input_error("Toggle a visible category")));
        }
        let gallery = &mut document.panel_state.language.theme_colors_gallery;
        gallery.catalog.toggle_category(category);
        gallery.context_category = None;
        gallery.context_leaf = None;
        return Some(replace_sample_target::<SERVER>(
            ctx,
            document,
            "ThemeColors",
            site,
            "theme-colors-tree",
        ));
    }
    if let Some(category) = value.strip_prefix("cat-menu:") {
        let slug = crate::components::language::category_slug(category);
        if !site.owns(document, &format!("theme-colors-cat-ctx-{slug}"), event) {
            return Some(Err(input_error("Open a category context menu")));
        }
        let gallery = &mut document.panel_state.language.theme_colors_gallery;
        gallery.context_leaf = None;
        gallery.context_category = if gallery.context_category.as_deref() == Some(category) {
            None
        } else {
            Some(category.to_owned())
        };
        return Some(replace_sample_target::<SERVER>(
            ctx,
            document,
            "ThemeColors",
            site,
            "theme-colors-sidebar",
        ));
    }
    if value == "ctx-expand-all" && site.owns(document, "theme-colors-ctx-expand", event) {
        let gallery = &mut document.panel_state.language.theme_colors_gallery;
        gallery.catalog.set_expand_all(true);
        gallery.context_category = None;
        return Some(site.replace::<SERVER>(ctx, document, "ThemeColors"));
    }
    if value == "ctx-collapse-all" && site.owns(document, "theme-colors-ctx-collapse", event) {
        let gallery = &mut document.panel_state.language.theme_colors_gallery;
        gallery.catalog.set_expand_all(false);
        gallery.context_category = None;
        return Some(site.replace::<SERVER>(ctx, document, "ThemeColors"));
    }
    None
}

fn handle_leaf_tap<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut Document,
    site: Site,
    event: &Interaction<T>,
) -> Option<ActionResult> {
    let value = event.input_value.as_str();
    if let Some(slug) = value.strip_prefix("leaf-menu:") {
        if !site.owns(document, &format!("theme-colors-leaf-ctx-{slug}"), event)
            && !site.owns(document, &format!("theme-colors-leaf-{slug}"), event)
        {
            return Some(Err(input_error("Select a color entry")));
        }
        let gallery = &mut document.panel_state.language.theme_colors_gallery;
        let Some(entry) = gallery
            .catalog
            .preview_theme()
            .entries
            .iter()
            .find(|entry| entry.slug == slug)
        else {
            return Some(Err(input_error("Find the selected theme color")));
        };
        let rgba = entry.color.rounded_bytes();
        gallery.context_category = None;
        gallery.context_leaf = Some((slug.to_owned(), rgba));
        return Some(replace_sample_target::<SERVER>(
            ctx,
            document,
            "ThemeColors",
            site,
            "theme-colors-sidebar",
        ));
    }
    if value == "ctx-filter-value"
        && site.owns(document, "theme-colors-ctx-filter-value", event)
    {
        let gallery = &mut document.panel_state.language.theme_colors_gallery;
        if let Some((_, rgba)) = gallery.context_leaf.take() {
            gallery.catalog.filter_by_value(rgba);
        }
        return Some(replace_sample_target::<SERVER>(
            ctx,
            document,
            "ThemeColors",
            site,
            "theme-colors-panes",
        ));
    }
    if value == "ctx-show-all" && site.owns(document, "theme-colors-ctx-show-all", event) {
        let gallery = &mut document.panel_state.language.theme_colors_gallery;
        gallery.context_leaf = None;
        gallery.catalog.show_all_values();
        return Some(replace_sample_target::<SERVER>(
            ctx,
            document,
            "ThemeColors",
            site,
            "theme-colors-panes",
        ));
    }
    None
}

fn handle_copy_tap<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut Document,
    site: Site,
    event: &Interaction<T>,
) -> ActionResult {
    let value = event.input_value.as_str();
    let copied = document
        .panel_state
        .language
        .theme_colors_gallery
        .catalog
        .preview_theme()
        .entries
        .iter()
        .find(|entry| {
            entry.color.hex() == value
                && site.owns(document, &format!("theme-colors-copy-{}", entry.slug), event)
        })
        .copied();
    if let Some(entry) = copied {
        let hex = entry.color.hex();
        let gallery = &mut document.panel_state.language.theme_colors_gallery;
        gallery.copied_slug = Some(entry.slug.to_owned());
        gallery.copied_value = Some(format!("Copied {hex} to clipboard"));
        return site.replace::<SERVER>(ctx, document, "ThemeColors");
    }
    Err(input_error("Choose a Theme Colors command"))
}

impl Gallery {
    pub(in super::super) fn render<const SERVER: bool>(&self) -> Html {
        let act = action::<SERVER>();
        let toolbar = self.render_toolbar::<SERVER>(&act);
        let options_row = self.render_options::<SERVER>(&act);
        let panes = self.render_panes::<SERVER>(&act);
        let notice = self.copied_value.as_ref().map(|text| {
            let live = LiveRegion::new("theme-colors-notice", AnnouncementPriority::Polite)
                .with_initial_message(text.clone())
                .with_utility_classes("kit-theme-notice")
                .render();
            foundation_ui_runtime::html! {
                <Stack id="theme-colors-notice-wrap" class="kit-theme-notice-wrap">
                    {live}
                </Stack>
            }
        });

        foundation_ui_runtime::html! {
            <Stack id="theme-colors-gallery" class="kit-theme-page" spacing="12">
                {toolbar}
                {options_row}
                {panes}
                {notice}
            </Stack>
        }
    }

    fn render_toolbar<const SERVER: bool>(&self, act: &str) -> Html {
        let preview = self.catalog.preview_theme();
        let active = self.catalog.active_theme();
        let chevron = Icon::new("theme-colors-selector-chevron", "")
            .with_size(14)
            .with_utility_classes("icon-tint kit-theme-chevron")
            .render("/explorer-media/chevron-down.svg");
        let selector_label = Label::new("theme-colors-selector-label", preview.name)
            .with_utility_classes("kit-theme-selector-label")
            .render();
        let trigger_face = foundation_ui_runtime::html! {
            <Stack axis="horizontal" align="center" class="kit-theme-selector-face">
                {selector_label}
                {chevron}
            </Stack>
        };
        let trigger = Button::new("theme-colors-selector", preview.name, act.to_owned())
            .with_value("selector")
            .with_utility_classes("kit-theme-selector-btn");
        let trigger = if SERVER {
            trigger.with_action_state()
        } else {
            trigger
        };
        let entries = self
            .catalog
            .sorted_themes()
            .into_iter()
            .map(|(_, theme)| {
                let item = MenuCommand::new(
                    format!("theme-colors-theme-{}", theme.id),
                    theme.name,
                    act.to_owned(),
                    format!("preview:{}", theme.id),
                )
                .with_checked(theme.id == active.id);
                MenuEntry::Command(if SERVER { item.with_action_state() } else { item })
            })
            .collect();
        let selector = Menu::new("theme-colors-selector-menu", "Theme", trigger, entries)
            .with_trigger_content(trigger_face)
            .with_popup_id("theme-colors-selector-popup")
            .with_popup_anchor("theme-colors-selector")
            .with_popup_classes("kit-theme-selector-popup popover dismiss-on-trigger")
            .render(self.selector_open);

        let mut set_btn = Button::new("theme-colors-set", "Set Theme", act.to_owned())
            .with_value("set-theme")
            .with_utility_classes("kit-theme-set-btn");
        if SERVER {
            set_btn = set_btn.with_action_state();
        }

        foundation_ui_runtime::html! {
            <Stack id="theme-colors-toolbar" axis="horizontal" align="center" spacing="8" class="kit-theme-toolbar">
                {selector}
                {set_btn.render(true)}
            </Stack>
        }
    }

    fn render_options<const SERVER: bool>(&self, act: &str) -> Html {
        let trigger = Button::new("theme-colors-options", "Options", act.to_owned())
            .with_value("options")
            .with_utility_classes("kit-theme-options-trigger");
        let trigger = if SERVER {
            trigger.with_action_state()
        } else {
            trigger
        };
        let inherited = MenuCommand::new(
            "theme-colors-option-inherited",
            "Inherited Colors",
            act.to_owned(),
            "option-inherited",
        )
        .with_checked(self.catalog.inherited_colors());
        let expand = MenuCommand::new(
            "theme-colors-option-expand",
            "Expand All",
            act.to_owned(),
            "option-expand",
        )
        .with_checked(self.catalog.expand_all_enabled());
        let entries = vec![
            MenuEntry::Command(if SERVER {
                inherited.with_action_state()
            } else {
                inherited
            }),
            MenuEntry::Command(if SERVER {
                expand.with_action_state()
            } else {
                expand
            }),
        ];
        let menu = Menu::new("theme-colors-options-menu", "Options", trigger, entries)
            .with_popup_id("theme-colors-options-popup")
            .with_popup_anchor("theme-colors-options")
            .with_popup_classes("kit-alert-menu kit-theme-options-menu popover dismiss-on-trigger")
            .render(self.options_open);
        foundation_ui_runtime::html! {
            <Stack id="theme-colors-options-row" axis="horizontal" class="kit-theme-options-row">
                {menu}
            </Stack>
        }
    }

    fn render_panes<const SERVER: bool>(&self, act: &str) -> Html {
        let groups = self.catalog.filtered_groups();
        let sidebar = self.render_sidebar::<SERVER>(act, &groups);
        let sample_pane = self.render_sample_pane::<SERVER>(act, &groups);
        foundation_ui_runtime::html! {
            <Stack id="theme-colors-panes" axis="horizontal" spacing="16" class="kit-theme-panes">
                {sidebar}
                {sample_pane}
            </Stack>
        }
    }

    fn render_sidebar<const SERVER: bool>(
        &self,
        act: &str,
        groups: &[FilteredThemeGroup],
    ) -> Html {
        let mut search = TextInput::new("theme-colors-search", "Search...")
            .with_search_icon()
            .with_placeholder("Search...")
            .with_change(act.to_owned())
            .with_submit(act.to_owned())
            .with_utility_classes("kit-theme-search");
        if SERVER {
            search = search.with_action_state();
        }
        let search_field = search.render(self.catalog.query().to_owned());

        let category_rows = groups
            .iter()
            .map(|group| self.render_sidebar_group::<SERVER>(act, group))
            .collect::<Vec<_>>();

        let cat_menu = self.context_category.as_ref().map(|category| {
            let expand = MenuCommand::new(
                "theme-colors-ctx-expand",
                "Expand All",
                act.to_owned(),
                "ctx-expand-all",
            );
            let collapse = MenuCommand::new(
                "theme-colors-ctx-collapse",
                "Collapse All",
                act.to_owned(),
                "ctx-collapse-all",
            );
            let slug = crate::components::language::category_slug(category);
            Menu::popup(
                "theme-colors-category-menu",
                vec![
                    MenuEntry::Command(if SERVER {
                        expand.with_action_state()
                    } else {
                        expand
                    }),
                    MenuEntry::Command(if SERVER {
                        collapse.with_action_state()
                    } else {
                        collapse
                    }),
                ],
            )
            .with_popup_anchor(format!("theme-colors-cat-{slug}"))
            .with_popup_classes("kit-theme-ctx-popup")
            .render(true)
        });

        let leaf_menu = self.context_leaf.as_ref().map(|(slug, _)| {
            let filter = MenuCommand::new(
                "theme-colors-ctx-filter-value",
                "Filter By Value",
                act.to_owned(),
                "ctx-filter-value",
            );
            let show_all = MenuCommand::new(
                "theme-colors-ctx-show-all",
                "Show All Values",
                act.to_owned(),
                "ctx-show-all",
            );
            Menu::popup(
                "theme-colors-leaf-menu",
                vec![
                    MenuEntry::Command(if SERVER {
                        filter.with_action_state()
                    } else {
                        filter
                    }),
                    MenuEntry::Command(if SERVER {
                        show_all.with_action_state()
                    } else {
                        show_all
                    }),
                ],
            )
            .with_popup_anchor(format!("theme-colors-leaf-{slug}"))
            .with_popup_classes("kit-theme-ctx-popup")
            .render(true)
        });

        foundation_ui_runtime::html! {
            <Stack id="theme-colors-sidebar" class="kit-theme-sidebar" spacing="12">
                {search_field}
                <Scroll id="theme-colors-tree-scroll" class="kit-theme-tree-scroll preserve-viewport">
                    <Stack id="theme-colors-tree" class="kit-theme-tree" spacing="2">
                        {category_rows}
                    </Stack>
                </Scroll>
                {cat_menu}
                {leaf_menu}
            </Stack>
        }
    }

    fn render_sidebar_group<const SERVER: bool>(
        &self,
        act: &str,
        group: &FilteredThemeGroup,
    ) -> Html {
        let expanded = self.catalog.is_expanded(group.name);
        let chevron_asset = if expanded {
            "/explorer-media/chevron-down.svg"
        } else {
            "/explorer-media/chevron-right.svg"
        };
        let chevron = Icon::new(format!("theme-colors-cat-chevron-{}", group.slug), "")
            .with_size(16)
            .with_utility_classes("icon-tint kit-theme-cat-chevron")
            .render(chevron_asset);
        let cat_label = Label::new(format!("theme-colors-cat-label-{}", group.slug), group.name)
            .with_utility_classes("kit-theme-cat-label")
            .render();
        let cat_face = foundation_ui_runtime::html! {
            <Stack axis="horizontal" align="center" class="kit-theme-cat-face">
                {cat_label}
                {chevron}
            </Stack>
        };
        let cat_btn_id = format!("theme-colors-cat-{}", group.slug);
        let ctx_id = format!("theme-colors-cat-ctx-{}", group.slug);
        let mut cat_btn = Button::new(cat_btn_id, group.name, act.to_owned())
            .with_value(format!("toggle-cat:{}", group.name))
            .with_utility_classes(format!(
                "kit-theme-cat-btn input-context-trigger-{ctx_id}"
            ));
        let mut ctx_trigger = Button::new(ctx_id, "Category actions", act.to_owned())
            .with_value(format!("cat-menu:{}", group.name))
            .with_utility_classes("kit-theme-ctx-hidden");
        if SERVER {
            cat_btn = cat_btn.with_action_state();
            ctx_trigger = ctx_trigger.with_action_state();
        }

        let leaves = expanded.then(|| {
            let items = group
                .entries
                .iter()
                .map(|entry| render_sidebar_leaf::<SERVER>(act, entry))
                .collect::<Vec<_>>();
            foundation_ui_runtime::html! {
                <Stack id={format!("theme-colors-leaves-{}", group.slug)} class="kit-theme-leaves" spacing="2">
                    {items}
                </Stack>
            }
        });

        foundation_ui_runtime::html! {
            <Stack id={format!("theme-colors-tree-group-{}", group.slug)} class="kit-theme-tree-group" spacing="2">
                {cat_btn.render_with_content(cat_face, true)}
                {ctx_trigger.render(true)}
                {leaves}
            </Stack>
        }
    }

    fn render_sample_pane<const SERVER: bool>(
        &self,
        act: &str,
        groups: &[FilteredThemeGroup],
    ) -> Html {
        let preview = self.catalog.preview_theme();
        let checkerboard = checkerboard_surface(
            "theme-colors-checkerboard",
            preview.is_dark,
            100,
            80,
            12,
            "kit-theme-checkerboard",
        );
        let text_polarity = if preview.is_dark {
            "kit-theme-samples-dark"
        } else {
            "kit-theme-samples-light"
        };
        let group_blocks = groups
            .iter()
            .enumerate()
            .map(|(index, group)| {
                self.render_sample_group::<SERVER>(
                    act,
                    group,
                    index + 1 == groups.len(),
                    text_polarity,
                )
            })
            .collect::<Vec<_>>();

        foundation_ui_runtime::html! {
            <Stack id="theme-colors-samples" class={format!("kit-theme-samples {text_polarity}")}>
                {checkerboard}
                <Scroll id="theme-colors-samples-scroll" class="kit-theme-samples-scroll preserve-viewport">
                    <Stack id="theme-colors-samples-list" class="kit-theme-samples-list" spacing="16">
                        {group_blocks}
                    </Stack>
                </Scroll>
            </Stack>
        }
    }

    fn render_sample_group<const SERVER: bool>(
        &self,
        act: &str,
        group: &FilteredThemeGroup,
        is_last: bool,
        text_polarity: &str,
    ) -> Html {
        let items = group
            .entries
            .iter()
            .map(|entry| self.render_sample_item::<SERVER>(act, entry, text_polarity))
            .collect::<Vec<_>>();
        let class = if is_last {
            "kit-theme-sample-group kit-theme-sample-group-last"
        } else {
            "kit-theme-sample-group"
        };
        let heading = Label::new(format!("theme-colors-group-{}", group.slug), group.name)
            .with_utility_classes("kit-theme-group-heading")
            .render();
        foundation_ui_runtime::html! {
            <Stack id={format!("theme-colors-section-{}", group.slug)} class={class} spacing="0">
                {heading}
                <Stack class="kit-theme-group-rule"/>
                <Stack id={format!("theme-colors-grid-{}", group.slug)} axis="horizontal" class="kit-theme-swatch-grid">
                    {items}
                </Stack>
            </Stack>
        }
    }

    fn render_sample_item<const SERVER: bool>(
        &self,
        act: &str,
        entry: &ThemeColorEntry,
        text_polarity: &str,
    ) -> Html {
        let swatch = color_swatch_surface(
            format!("theme-colors-swatch-{}", entry.slug),
            entry.color,
            64,
            "kit-theme-swatch-box",
        );
        let dot = entry.inherited.then(|| {
            foundation_ui_runtime::html! {
                <Stack id={format!("theme-colors-item-dot-{}", entry.slug)} class="kit-theme-inherited-dot"/>
            }
        });
        let name_class = if entry.inherited {
            "kit-theme-item-name kit-theme-item-name-muted"
        } else {
            "kit-theme-item-name"
        };
        let hex = entry.color.hex();
        let copy_id = format!("theme-colors-copy-{}", entry.slug);
        let copy_icon_asset = if self.copied_slug.as_deref() == Some(entry.slug) {
            "/explorer-media/check.svg"
        } else {
            "/explorer-media/copy.svg"
        };
        let copy_icon = Icon::new(format!("theme-colors-copy-icon-{}", entry.slug), "")
            .with_size(12)
            .with_utility_classes("icon-tint kit-theme-copy-icon")
            .render(copy_icon_asset);
        let copy_btn = Clipboard::new(copy_id, format!("Copy {hex}"), act.to_owned());
        let copy_html = copy_btn.render_with_content(hex.clone(), copy_icon, "kit-theme-copy-btn");
        let name_label = Label::new(format!("theme-colors-name-{}", entry.slug), entry.name)
            .with_utility_classes(name_class)
            .render();
        let hex_label = Label::new(format!("theme-colors-hex-{}", entry.slug), hex)
            .with_utility_classes("kit-theme-item-hex")
            .render();
        foundation_ui_runtime::html! {
            <Stack id={format!("theme-colors-item-{}", entry.slug)} axis="horizontal" align="center" spacing="12" class={format!("kit-theme-item {text_polarity}")}>
                {swatch}
                <Stack class="kit-theme-item-meta" spacing="4">
                    <Stack axis="horizontal" align="center" spacing="6">
                        {dot}
                        {name_label}
                    </Stack>
                    <Stack axis="horizontal" align="center" spacing="6">
                        {hex_label}
                        {copy_html}
                    </Stack>
                </Stack>
            </Stack>
        }
    }
}

fn render_sidebar_leaf<const SERVER: bool>(act: &str, entry: &ThemeColorEntry) -> Html {
    let dot = entry.inherited.then(|| {
        foundation_ui_runtime::html! {
            <Stack id={format!("theme-colors-leaf-dot-{}", entry.slug)} class="kit-theme-inherited-dot"/>
        }
    });
    let swatch = color_swatch_surface(
        format!("theme-colors-leaf-swatch-{}", entry.slug),
        entry.color,
        16,
        "kit-theme-leaf-swatch",
    );
    let leaf_id = format!("theme-colors-leaf-{}", entry.slug);
    let ctx_id = format!("theme-colors-leaf-ctx-{}", entry.slug);
    let leaf_label = Label::new(format!("theme-colors-leaf-label-{}", entry.slug), entry.name)
        .with_utility_classes("kit-theme-leaf-label")
        .render();
    let face = foundation_ui_runtime::html! {
        <Stack axis="horizontal" align="center" class="kit-theme-leaf-face">
            <Stack axis="horizontal" align="center" spacing="6" class="kit-theme-leaf-name-wrap">
                {dot}
                {leaf_label}
            </Stack>
            {swatch}
        </Stack>
    };
    let mut leaf_btn = Button::new(leaf_id, entry.name, act.to_owned())
        .with_value(format!("leaf-menu:{}", entry.slug))
        .with_utility_classes(format!(
            "kit-theme-leaf-btn input-context-trigger-{ctx_id}"
        ));
    let mut ctx_trigger = Button::new(ctx_id, "Color entry actions", act.to_owned())
        .with_value(format!("leaf-menu:{}", entry.slug))
        .with_utility_classes("kit-theme-ctx-hidden");
    if SERVER {
        leaf_btn = leaf_btn.with_action_state();
        ctx_trigger = ctx_trigger.with_action_state();
    }
    foundation_ui_runtime::html! {
        <Stack class="kit-theme-leaf-row">
            {leaf_btn.render_with_content(face, true)}
            {ctx_trigger.render(true)}
        </Stack>
    }
}
