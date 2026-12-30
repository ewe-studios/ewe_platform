//! Shared desktop application menu bar for Component Explorer.

use crate::components::{
    menus::{AppMenuBar, Menu, MenuCommand, MenuEntry},
    Button,
};
use foundation_ui_runtime::{
    action::{ActionResult, Context, Interaction, Origin},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use super::{
    catalog, desktop, input_error, live, native_desktop, origin, render_context, show_catalog,
    with_state, Section,
};
use crate::stories::explorer::document::{Appearance, Document, Locale};

/// Render the shared four-group application menu bar for the desktop shell.
pub(super) fn render<const SERVER: bool>(state: &Document) -> Html {
    build::<SERVER>(state).render()
}

fn build<const SERVER: bool>(state: &Document) -> AppMenuBar {
    let open_action = typed_action_reference::<AppMenuOpen<SERVER>, String>();
    let cmd_action = typed_action_reference::<AppMenuCommand<SERVER>, String>();
    AppMenuBar::new(
        "app-menu-bar",
        "Application menu",
        vec![
            application_menu(state, &open_action, &cmd_action),
            edit_menu(state, &cmd_action),
            go_menu(state, &cmd_action),
            help_menu(state, &open_action, &cmd_action),
        ],
    )
}

fn command(
    state: &Document,
    action: &str,
    name: &'static str,
    label: &'static str,
    value: &'static str,
) -> MenuCommand {
    MenuCommand::new(name, label, action.to_owned(), state.action_value(value))
}

fn application_menu(state: &Document, open_action: &str, cmd_action: &str) -> Menu {
    let light = matches!(state.appearance, Appearance::System);
    let appearance_menu = Menu::new(
        "app-menu-appearance",
        "Appearance",
        Button::passive("app-menu-appearance-trigger", "Appearance"),
        vec![
            MenuEntry::Command(
                command(
                    state,
                    cmd_action,
                    "app-menu-appearance-light",
                    "Light",
                    "appearance:light",
                )
                .with_checked(light),
            ),
            MenuEntry::Command(
                command(
                    state,
                    cmd_action,
                    "app-menu-appearance-dark",
                    "Dark",
                    "appearance:dark",
                )
                .with_checked(!light),
            ),
        ],
    );

    let locale = state.locale();
    let language_menu = Menu::new(
        "app-menu-language",
        "Language",
        Button::passive("app-menu-language-trigger", "Language"),
        vec![
            MenuEntry::Command(
                command(
                    state,
                    cmd_action,
                    "app-menu-language-en",
                    "English",
                    "language:en",
                )
                .with_checked(locale == Locale::English),
            ),
            MenuEntry::Command(
                command(
                    state,
                    cmd_action,
                    "app-menu-language-zh",
                    "简体中文",
                    "language:zh",
                )
                .with_checked(locale == Locale::Chinese),
            ),
            MenuEntry::Command(
                command(
                    state,
                    cmd_action,
                    "app-menu-language-fr",
                    "Français",
                    "language:fr",
                )
                .with_checked(locale == Locale::French),
            ),
        ],
    );

    Menu::new(
        "app-menu-application",
        "Component Explorer",
        Button::passive("app-menu-application-trigger", "Component Explorer"),
        vec![
            MenuEntry::Command(command(
                state,
                cmd_action,
                "app-menu-about",
                "About",
                "about",
            )),
            MenuEntry::Separator,
            MenuEntry::Command(
                MenuCommand::new(
                    "app-menu-open",
                    "Open...",
                    open_action.to_owned(),
                    state.action_value("app-menu-open"),
                )
                .with_shortcut("primary-o"),
            ),
            MenuEntry::Separator,
            MenuEntry::Submenu(appearance_menu, false),
            MenuEntry::Submenu(language_menu, false),
            MenuEntry::Separator,
            MenuEntry::Command(command(state, cmd_action, "app-menu-quit", "Quit", "quit")),
        ],
    )
}

fn edit_menu(state: &Document, cmd_action: &str) -> Menu {
    Menu::new(
        "app-menu-edit",
        "Edit",
        Button::passive("app-menu-edit-trigger", "Edit"),
        vec![
            MenuEntry::Command(command(
                state,
                cmd_action,
                "app-menu-undo",
                "Undo",
                "edit:undo",
            )),
            MenuEntry::Command(command(
                state,
                cmd_action,
                "app-menu-redo",
                "Redo",
                "edit:redo",
            )),
            MenuEntry::Separator,
            MenuEntry::Command(command(
                state,
                cmd_action,
                "app-menu-cut",
                "Cut",
                "edit:cut",
            )),
            MenuEntry::Command(command(
                state,
                cmd_action,
                "app-menu-copy",
                "Copy",
                "edit:copy",
            )),
            MenuEntry::Command(command(
                state,
                cmd_action,
                "app-menu-paste",
                "Paste",
                "edit:paste",
            )),
            MenuEntry::Separator,
            MenuEntry::Command(command(
                state,
                cmd_action,
                "app-menu-delete",
                "Delete",
                "edit:delete",
            )),
            MenuEntry::Command(command(
                state,
                cmd_action,
                "app-menu-delete-prev-word",
                "Delete Previous Word",
                "edit:delete-prev-word",
            )),
            MenuEntry::Command(command(
                state,
                cmd_action,
                "app-menu-delete-next-word",
                "Delete Next Word",
                "edit:delete-next-word",
            )),
            MenuEntry::Separator,
            MenuEntry::Command(command(
                state,
                cmd_action,
                "app-menu-find",
                "Find",
                "edit:find",
            )),
            MenuEntry::Separator,
            MenuEntry::Command(command(
                state,
                cmd_action,
                "app-menu-select-all",
                "Select All",
                "edit:select-all",
            )),
        ],
    )
}

fn go_menu(state: &Document, cmd_action: &str) -> Menu {
    Menu::new(
        "app-menu-go",
        "Go",
        Button::passive("app-menu-go-trigger", "Go"),
        vec![
            MenuEntry::Command(command(
                state,
                cmd_action,
                "app-menu-go-to",
                "Go to...",
                "go:command",
            )),
            MenuEntry::Command(command(
                state,
                cmd_action,
                "app-menu-themes",
                "Themes...",
                "go:themes",
            )),
        ],
    )
}

fn help_menu(state: &Document, open_action: &str, cmd_action: &str) -> Menu {
    Menu::new(
        "app-menu-help",
        "Help",
        Button::passive("app-menu-help-trigger", "Help"),
        vec![
            MenuEntry::Command(
                command(
                    state,
                    cmd_action,
                    "app-menu-documentation",
                    "Documentation",
                    "help:documentation",
                )
                .with_enabled(false),
            ),
            MenuEntry::Separator,
            MenuEntry::Command(MenuCommand::new(
                "app-menu-open-website",
                "Open Website",
                open_action.to_owned(),
                state.action_value("app-menu-open-website"),
            )),
        ],
    )
}

pub(super) fn refresh<const SERVER: bool>(ctx: &Context, state: &mut Document) -> ActionResult {
    let render = render_context(ctx, state);
    let bar = self::render::<SERVER>(state);
    let token = SERVER.then(|| state.action_value(""));
    state
        .mount
        .as_mut()
        .ok_or_else(|| input_error("The explorer view is no longer active"))?
        .replace_named(
            &render,
            ctx.receiver(),
            "app-menu-bar",
            &bar,
            token.as_ref(),
        )
}

pub(super) struct AppMenuOpen<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "app_menu_open")]
impl<const SERVER: bool> RenderPlatform for AppMenuOpen<SERVER> {
    fn origin() -> Option<Origin> {
        Some(origin::<SERVER>())
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The Open command switches to the Components page immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        with_state::<SERVER, _>(ctx, &event.input_value, |state, target| {
            if !matches!(target, "app-menu-open" | "app-menu-open-website") {
                return Err(input_error("Choose an application Open command"));
            }
            if state.mount.is_some() {
                state.check_event(target, &event)?;
            }
            let mounted = state.mount.is_some();
            desktop::close_drawer::<SERVER>(ctx, state)?;
            let was_panel_open = state.panel_open;
            state.panel_open = false;
            state.section = Section::Components;
            live::refresh(ctx, state)?;
            if !mounted || was_panel_open {
                return show_catalog::<SERVER>(ctx, state);
            }
            let render = render_context(ctx, state);
            let view = catalog::<SERVER>(state, &render, true);
            if native_desktop(ctx) {
                state.mounted_view()?.refresh(
                    &render,
                    ctx.receiver(),
                    &view,
                    &[
                        "gallery-overview",
                        "catalog-controls",
                        "story-catalog-controls",
                        "gallery-heading",
                    ],
                )?;
            }
            state.mounted_view()?.refresh(
                &render,
                ctx.receiver(),
                &view,
                &[
                    "catalog-components",
                    "catalog-stories",
                    "catalog-section-title",
                    "catalog-title",
                    "catalog-intro",
                    "component-section",
                    "story-section",
                ],
            )
        })?
    }
}

pub(super) struct AppMenuCommand<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "app_menu_command")]
impl<const SERVER: bool> RenderPlatform for AppMenuCommand<SERVER> {
    fn origin() -> Option<Origin> {
        Some(origin::<SERVER>())
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "Menu bar commands update the mounted view immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        with_state::<SERVER, _>(ctx, &event.input_value, |state, target| {
            let control = match target {
                "about" => "app-menu-about",
                "quit" => "app-menu-quit",
                "appearance:light" => "app-menu-appearance-light",
                "appearance:dark" => "app-menu-appearance-dark",
                "language:en" => "app-menu-language-en",
                "language:zh" => "app-menu-language-zh",
                "language:fr" => "app-menu-language-fr",
                "edit:undo" => "app-menu-undo",
                "edit:redo" => "app-menu-redo",
                "edit:cut" => "app-menu-cut",
                "edit:copy" => "app-menu-copy",
                "edit:paste" => "app-menu-paste",
                "edit:delete" => "app-menu-delete",
                "edit:delete-prev-word" => "app-menu-delete-prev-word",
                "edit:delete-next-word" => "app-menu-delete-next-word",
                "edit:find" => "app-menu-find",
                "edit:select-all" => "app-menu-select-all",
                "go:command" => "app-menu-go-to",
                "go:themes" => "app-menu-themes",
                _ => return Err(input_error("Choose an enabled application menu command")),
            };
            if state.mount.is_some() {
                state.check_event(control, &event)?;
            }
            match target {
                "appearance:light" => {
                    state.appearance = Appearance::System;
                    refresh_shell_and_bar::<SERVER>(ctx, state)
                }
                "appearance:dark" => {
                    state.appearance = Appearance::Inverted;
                    refresh_shell_and_bar::<SERVER>(ctx, state)
                }
                "go:themes" => {
                    state.appearance = match state.appearance {
                        Appearance::System => Appearance::Inverted,
                        Appearance::Inverted => Appearance::System,
                    };
                    refresh_shell_and_bar::<SERVER>(ctx, state)
                }
                "language:en" => {
                    state.selected_locale = Some(Locale::English);
                    refresh_shell_and_bar::<SERVER>(ctx, state)
                }
                "language:zh" => {
                    state.selected_locale = Some(Locale::Chinese);
                    refresh_shell_and_bar::<SERVER>(ctx, state)
                }
                "language:fr" => {
                    state.selected_locale = Some(Locale::French);
                    refresh_shell_and_bar::<SERVER>(ctx, state)
                }
                "go:command" => {
                    desktop::close_drawer::<SERVER>(ctx, state)?;
                    state.section = Section::Components;
                    state.selected_panel = Some("Command");
                    state.panel_open = true;
                    live::refresh(ctx, state)?;
                    show_catalog::<SERVER>(ctx, state)
                }
                _ => Ok(()),
            }
        })?
    }
}

fn refresh_shell_and_bar<const SERVER: bool>(ctx: &Context, state: &mut Document) -> ActionResult {
    let class = desktop::shell(state);
    let locale = state.locale();
    let shell = foundation_ui_runtime::html! {
        <Stack id="component-catalog" class={class} lang={locale.tag()} dir={locale.direction()}/>
    };
    let render = render_context(ctx, state);
    state
        .mounted_view()?
        .refresh(&render, ctx.receiver(), &shell, &["component-catalog"])?;
    refresh::<SERVER>(ctx, state)
}
