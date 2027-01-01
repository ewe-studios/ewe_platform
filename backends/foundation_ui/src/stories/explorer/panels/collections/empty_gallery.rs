//! Render the nine `Empty` Kit parity sections with independent state, dialogs, and links.

use std::num::NonZeroUsize;

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{
    action::{
        ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError,
    },
    view::{RenderPlatform, template_types::Html, typed_action_reference},
};

use crate::{
    components::{
        Button, Dialog, InputGroup, TextInput,
        collections::Empty,
        fields::FOCUS_ON_UPDATE_CLASS,
        overlays::{Notification, NotificationItem, NotificationKind, NotificationPlacement},
        visuals::{Avatar, AvatarGroup, AvatarSize, DrawingCommand, DrawingMark, Icon},
    },
    stories::explorer::{
        document::{input_error, with_state},
        panels::{Site, sample_actions},
    },
};

use super::Samples;
const PROJECTS: [&str; 3] = ["Design system", "Website", "Mobile app"];
const DOCS_URL: &str = "https://github.com/ewe-studios/ewe_platform";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EmptyDialog {
    UploadFiles,
    MessageAlex,
    InviteMembers,
    AddSharedFile,
}

impl EmptyDialog {
    const fn title(self) -> &'static str {
        match self {
            Self::UploadFiles => "Upload files",
            Self::MessageAlex => "Message Alex",
            Self::InviteMembers => "Invite members",
            Self::AddSharedFile => "添加文件",
        }
    }

    const fn message(self) -> &'static str {
        match self {
            Self::UploadFiles => {
                "Connect your file picker to this action to choose files for upload."
            }
            Self::MessageAlex => {
                "Your message composer can open here while the empty state stays in the background."
            }
            Self::InviteMembers => {
                "Your invitation form can compose the existing Input and Button components here."
            }
            Self::AddSharedFile => "选择要与团队共享的文件。",
        }
    }
}

/// Interactive state for the desktop `Empty` gallery.
#[derive(Debug)]
pub(in super::super) struct Gallery {
    project: Option<&'static str>,
    project_query: String,
    page_query: String,
    focus_project_search: bool,
    dialog: Option<EmptyDialog>,
    refresh_notified: bool,
    last_link: Option<&'static str>,
    legacy_added: bool,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            project: None,
            project_query: String::from("Archive"),
            page_query: String::new(),
            focus_project_search: false,
            dialog: None,
            refresh_notified: false,
            last_link: None,
            legacy_added: false,
        }
    }
}

struct LocalEmpty;
struct ServerEmpty;

#[foundation_ui_runtime::view_defaults(name = "change_explorer_empty_gallery")]
impl RenderPlatform for LocalEmpty {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "Empty gallery actions update state immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        handle::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerEmpty {
    type State = String;
    type Input = String;
    const NAME: &'static str = "change_explorer_empty_gallery";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "Empty gallery actions update state immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        handle::<true, _>(ctx, &event.state, &event)
    }
}

pub(in super::super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerEmpty)
    } else {
        actions.register(LocalEmpty)
    }
}

fn action<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerEmpty, String>()
    } else {
        typed_action_reference::<LocalEmpty, String>()
    }
}

fn handle<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "Empty")?;
        if matches!(event.event_name.as_str(), "input" | "change" | "submit") {
            let target = if site.owns(document, "empty-search", event) {
                Some(true)
            } else if site.owns(document, "empty-page-search", event) {
                Some(false)
            } else {
                None
            };
            let gallery = &mut document.panel_state.collections.empty_gallery;
            match target {
                Some(true) => {
                    gallery.project_query.clone_from(&event.input_value);
                    gallery.focus_project_search = false;
                    return site.replace::<SERVER>(ctx, document, "Empty");
                }
                Some(false) => {
                    gallery.page_query.clone_from(&event.input_value);
                    gallery.focus_project_search = false;
                    return site.replace::<SERVER>(ctx, document, "Empty");
                }
                None => return Err(input_error("Edit an Empty search field")),
            }
        }
        if !matches!(event.event_name.as_str(), "tap" | "click") {
            return Err(input_error("Activate an Empty gallery control"));
        }
        let command = event.input_value.as_str();
        let owned = match command {
            "create-project" => site.owns(document, "empty-create-project", event),
            "import-sample" => site.owns(document, "empty-import-sample", event),
            "reset-example" => site.owns(document, "empty-reset-example", event),
            "upload-files" => site.owns(document, "empty-upload-files", event),
            "refresh" => site.owns(document, "empty-refresh", event),
            "refresh-close" => site.owns(document, "empty-refresh-notice-close", event),
            "leave-message" => site.owns(document, "empty-leave-message", event),
            "invite-members" => site.owns(document, "empty-invite-members", event),
            "add-shared-file" => site.owns(document, "empty-add-shared-file", event),
            "dialog-close" => site.owns(document, "empty-dialog-close", event),
            "clear-search" => site.owns(document, "empty-clear-search", event),
            "empty-search" => site.owns(document, "empty-search-clear", event),
            "empty-page-search" => site.owns(document, "empty-page-search-clear", event),
            DOCS_URL => {
                site.owns(document, "empty-learn-more", event)
                    || site.owns(document, "empty-read-docs", event)
            }
            _ => false,
        };
        if !owned {
            return Err(input_error("Activate the mounted Empty control"));
        }
        document
            .panel_state
            .collections
            .empty_gallery
            .apply(command)?;
        site.replace::<SERVER>(ctx, document, "Empty")
    })?
}

impl Gallery {
    pub(in super::super) fn apply(&mut self, command: &str) -> Result<(), ErrorTrace<ActionError>> {
        self.focus_project_search = false;
        match command {
            "create-project" => self.project = Some("Untitled project"),
            "import-sample" => self.project = Some("Starter project"),
            "reset-example" => self.project = None,
            "upload-files" => self.dialog = Some(EmptyDialog::UploadFiles),
            "refresh" => self.refresh_notified = true,
            "refresh-close" => self.refresh_notified = false,
            "leave-message" => self.dialog = Some(EmptyDialog::MessageAlex),
            "invite-members" => self.dialog = Some(EmptyDialog::InviteMembers),
            "add-shared-file" => self.dialog = Some(EmptyDialog::AddSharedFile),
            "dialog-close" => self.dialog = None,
            "clear-search" | "empty-search" => {
                self.project_query.clear();
                self.focus_project_search = true;
            }
            "empty-page-search" => {
                self.page_query.clear();
            }
            DOCS_URL => self.last_link = Some(DOCS_URL),
            _ => return Err(input_error("Choose a named Empty command")),
        }
        Ok(())
    }

    pub(in super::super) fn apply_legacy(&mut self, command: &str) -> bool {
        match command {
            "add-file" => {
                self.legacy_added = true;
                true
            }
            "reset" => {
                *self = Self::default();
                true
            }
            _ => false,
        }
    }

    pub(in super::super) fn render<const SERVER: bool>(&self, ctx: &Ctx) -> Html {
        let act = action::<SERVER>();
        let sections = vec![
            self.render_default::<SERVER>(&act),
            Self::render_outline::<SERVER>(&act),
            Self::render_background::<SERVER>(&act),
            Self::render_avatar::<SERVER>(&act),
            Self::render_avatar_group::<SERVER>(&act),
            self.render_search::<SERVER>(&act),
            self.render_custom_content::<SERVER>(&act),
            Self::render_constrained::<SERVER>(&act),
            Self::render_minimal(),
        ];
        let dialog = self
            .dialog
            .map(|kind| Self::render_dialog::<SERVER>(kind, &act));
        let notice = self
            .refresh_notified
            .then(|| render_refresh_notice::<SERVER>(&act));
        let legacy = self.render_legacy_controls::<SERVER>(ctx);

        foundation_ui_runtime::html! {
            <Stack id="empty-gallery" class="example-block kit-empty-page" spacing="0">
                {sections}
                {dialog}
                {notice}
                {legacy}
            </Stack>
        }
    }

    fn render_default<const SERVER: bool>(&self, act: &str) -> Html {
        let body = if let Some(project) = self.project {
            let icon = Icon::new("empty-default-project-icon", "")
                .with_size(16)
                .with_utility_classes("icon-tint kit-empty-folder-icon")
                .render("/explorer-media/folder.svg");
            let reset = action_button::<SERVER>(
                "empty-reset-example",
                "Reset example",
                act,
                "reset-example",
                "kit-empty-btn-outline",
            )
            .render(true);
            foundation_ui_runtime::html! {
                <Stack id="empty-default" class="kit-empty-created" align="center" spacing="16">
                    <Stack id="empty-default-project-row" axis="horizontal" align="center" spacing="8" class="kit-empty-project-row">
                        {icon}
                        <Text id="empty-default-project" class="kit-empty-project-name">{project}</Text>
                    </Stack>
                    {reset}
                </Stack>
            }
        } else {
            let media = Empty::icon_tile(
                "empty-default-tile",
                "empty-default-icon",
                "/explorer-media/folder.svg",
                "Folder",
                "kit-empty-icon-tile",
                "icon-tint kit-empty-tile-glyph",
            );
            let create = action_button::<SERVER>(
                "empty-create-project",
                "Create project",
                act,
                "create-project",
                "kit-empty-btn-outline",
            )
            .render(true);
            let import = action_button::<SERVER>(
                "empty-import-sample",
                "Import sample",
                act,
                "import-sample",
                "kit-empty-btn-outline",
            )
            .render(true);
            let actions = foundation_ui_runtime::html! {
                <Stack id="empty-default-actions" axis="horizontal" align="center" spacing="8" class="kit-empty-actions kit-empty-default-actions">
                    {create}{import}
                </Stack>
            };
            let learn_more =
                link_button::<SERVER>("empty-learn-more", "Learn more", act).render(true);

            Empty::new("empty-default", "No projects yet")
                .with_media(media)
                .with_description(
                    "You haven't created any projects yet. Get started by creating your first project.",
                )
                .with_content(actions)
                .with_extra(learn_more)
                .with_utility_classes("kit-empty-default-min")
                .with_header_classes("kit-empty-header kit-empty-default-header")
                .with_title_classes("kit-empty-title")
                .with_description_classes("kit-empty-description")
                .with_content_classes("kit-empty-content")
                .with_extra_classes("kit-empty-extra")
                .render()
        };

        section(
            "empty-default",
            "Default",
            "A named header, multiple actions, and an extra child below the content. Actions update this example.",
            body,
        )
    }

    fn render_outline<const SERVER: bool>(act: &str) -> Html {
        let icon = Icon::new("empty-outline-icon", "")
            .with_size(16)
            .with_utility_classes("kit-empty-tile-glyph-inline")
            .render_inline(hard_drive_marks())
            .expect("Valid hard drive icon marks");
        let media = foundation_ui_runtime::html! {
            <Stack id="empty-outline-tile" align="center" class="kit-empty-icon-tile">
                {icon}
            </Stack>
        };
        let upload = action_button::<SERVER>(
            "empty-upload-files",
            "Upload files…",
            act,
            "upload-files",
            "kit-empty-btn-outline kit-empty-btn-small",
        )
        .render(true);
        let inner = Empty::new("empty-outline", "Cloud storage is empty")
            .with_media(media)
            .with_description("Upload files to your cloud storage to access them anywhere.")
            .with_content(upload)
            .with_dashed_border(true)
            .with_utility_classes("kit-empty-outline-panel")
            .with_header_classes("kit-empty-header")
            .with_title_classes("kit-empty-title")
            .with_description_classes("kit-empty-description")
            .with_content_classes("kit-empty-content")
            .render();

        section(
            "empty-outline",
            "Outline",
            "Add a border through Styled; the component already supplies the dashed treatment.",
            inner,
        )
    }

    fn render_background<const SERVER: bool>(act: &str) -> Html {
        let media = Empty::icon_tile(
            "empty-background-tile",
            "empty-background-icon",
            "/explorer-media/bell.svg",
            "Bell",
            "kit-empty-icon-tile kit-empty-tile-white",
            "icon-tint kit-empty-tile-glyph",
        );
        let icon = Icon::new("empty-refresh-icon", "")
            .with_size(16)
            .with_utility_classes("icon-tint kit-empty-btn-icon")
            .render("/explorer-media/rotate-cw.svg");
        let label = foundation_ui_runtime::html! {
            <Text id="empty-refresh-label" class="kit-empty-btn-label">{"Refresh"}</Text>
        };
        let refresh = action_button::<SERVER>(
            "empty-refresh",
            "Refresh",
            act,
            "refresh",
            "kit-empty-btn-outline kit-empty-btn-icon-pad",
        )
        .render_with_icons(
            Some(icon),
            Some(label),
            None,
            "8",
            "kit-empty-btn-face",
            true,
        );

        let inner = Empty::new("empty-background", "No notifications")
            .with_media(media)
            .with_description("You're all caught up. New notifications will appear here.")
            .with_content(refresh)
            .with_utility_classes("kit-empty-muted-panel")
            .with_header_classes("kit-empty-header")
            .with_title_classes("kit-empty-title")
            .with_description_classes("kit-empty-description-wide")
            .with_content_classes("kit-empty-content")
            .render();

        section(
            "empty-background",
            "Background",
            "A semantic background can blend an empty state into its surrounding surface.",
            inner,
        )
    }

    fn render_avatar<const SERVER: bool>(act: &str) -> Html {
        let media = Avatar::new("empty-avatar-alex", "Alex Morgan")
            .with_size(AvatarSize::Medium)
            .render(Some("/explorer-media/avatar-jason.png".into()));
        let leave = action_button::<SERVER>(
            "empty-leave-message",
            "Leave a message…",
            act,
            "leave-message",
            "kit-empty-btn-outline kit-empty-btn-small",
        )
        .render(true);

        let inner = Empty::new("empty-avatar", "Alex is offline")
            .with_media(media)
            .with_description("You can leave a message for Alex to read when they're back.")
            .with_content(leave)
            .with_header_classes("kit-empty-header")
            .with_title_classes("kit-empty-title")
            .with_description_classes("kit-empty-description")
            .with_content_classes("kit-empty-content")
            .render();

        section(
            "empty-avatar",
            "Avatar",
            "Default media keeps the Avatar component's own size and appearance.",
            inner,
        )
    }

    fn render_avatar_group<const SERVER: bool>(act: &str) -> Html {
        let members = [
            (
                Avatar::new("empty-group-alex", "Alex Morgan"),
                Some("/explorer-media/avatar-jason.png".into()),
            ),
            (
                Avatar::new("empty-group-taylor", "Taylor Lee"),
                Some("/explorer-media/avatar-28998859.png".into()),
            ),
            (
                Avatar::new("empty-group-sam", "Sam Chen"),
                Some("/explorer-media/avatar-20092316.jpg".into()),
            ),
        ];
        let media = AvatarGroup::new(
            "empty-avatar-group-media",
            NonZeroUsize::new(3).expect("Three group avatars"),
        )
        .with_size(AvatarSize::Medium)
        .with_overlap()
        .with_reversed()
        .with_utility_classes("avatar-portraits")
        .render(&members);

        let plus = Icon::new("empty-invite-members-icon", "")
            .with_size(14)
            .with_utility_classes("icon-tint kit-empty-btn-icon")
            .render("/explorer-media/plus.svg");
        let label = foundation_ui_runtime::html! {
            <Text id="empty-invite-members-label" class="kit-empty-btn-label">{"Invite members…"}</Text>
        };
        let invite = action_button::<SERVER>(
            "empty-invite-members",
            "Invite members…",
            act,
            "invite-members",
            "kit-empty-btn-outline kit-empty-btn-small kit-empty-btn-small-icon",
        )
        .render_with_icons(
            Some(plus),
            Some(label),
            None,
            "4",
            "kit-empty-btn-face",
            true,
        );

        let inner = Empty::new("empty-avatar-group", "No team members")
            .with_media(media)
            .with_description("Invite your team to collaborate on this project.")
            .with_content(invite)
            .with_header_classes("kit-empty-header")
            .with_title_classes("kit-empty-title")
            .with_description_classes("kit-empty-description")
            .with_content_classes("kit-empty-content")
            .render();

        section(
            "empty-avatar-group",
            "Avatar group",
            "Compose AvatarGroup inside the same media slot; no new Empty variant is needed.",
            inner,
        )
    }

    fn render_search<const SERVER: bool>(&self, act: &str) -> Html {
        let mut field = TextInput::new("empty-search", "Search projects…")
            .with_placeholder("Search projects…")
            .with_change(act.to_owned())
            .with_submit(act.to_owned())
            .with_utility_classes("kit-empty-search-input");
        if self.focus_project_search {
            field = field.with_utility_classes(FOCUS_ON_UPDATE_CLASS);
        }
        if SERVER {
            field = field.with_action_state();
        }
        let mut group = InputGroup::new("empty-search-group", field)
            .with_utility_classes("kit-empty-search-box")
            .with_inline_start(InputGroup::addon_icon(
                "empty-search-icon",
                "Search",
                "/explorer-media/search.svg",
                16,
            ));
        if !self.project_query.is_empty() {
            let clear = Button::new("empty-search-clear", "Clear", act.to_owned())
                .with_face("×")
                .with_utility_classes("center-face kit-empty-inline-clear");
            let clear = if SERVER {
                clear.with_action_state()
            } else {
                clear
            };
            group = group.with_clear_action(clear);
        }
        let search_bar = group.render_frame(self.project_query.clone(), true);

        let query = self.project_query.to_lowercase();
        let matches: Vec<(usize, &'static str)> = PROJECTS
            .iter()
            .copied()
            .enumerate()
            .filter(|(_, name)| query.is_empty() || name.to_lowercase().contains(&query))
            .collect();

        let results = if matches.is_empty() {
            let clear_btn = action_button::<SERVER>(
                "empty-clear-search",
                "Clear search",
                act,
                "clear-search",
                "kit-empty-btn-outline",
            )
            .render(true);
            Empty::new("empty-search-empty", "No projects found")
                .with_description("Try a different search or clear the query to see all projects.")
                .with_content(clear_btn)
                .with_utility_classes("kit-empty-search-results")
                .with_header_classes("kit-empty-header")
                .with_title_classes("kit-empty-title")
                .with_description_classes("kit-empty-description")
                .with_content_classes("kit-empty-content")
                .render()
        } else {
            let rows: Vec<Html> = matches
                .into_iter()
                .map(|(idx, name)| {
                    let folder = Icon::new(format!("empty-project-row-{idx}-icon"), "")
                        .with_size(16)
                        .with_utility_classes("icon-tint kit-empty-folder-icon")
                        .render("/explorer-media/folder.svg");
                    foundation_ui_runtime::html! {
                        <Stack id={format!("empty-project-row-{idx}")} axis="horizontal" align="center" spacing="8" class="kit-empty-project-item">
                            {folder}
                            <Text id={format!("empty-project-row-{idx}-label")} class="kit-empty-project-item-text">{name}</Text>
                        </Stack>
                    }
                })
                .collect();
            foundation_ui_runtime::html! {
                <Stack id="empty-search-list" spacing="8" class="kit-empty-project-list">
                    {rows}
                </Stack>
            }
        };

        let container = foundation_ui_runtime::html! {
            <Stack id="empty-search-body" spacing="16" class="kit-empty-search-body">
                {search_bar}
                <Stack id="empty-search-results" class="kit-empty-results-min" align="center">
                    {results}
                </Stack>
            </Stack>
        };

        section(
            "empty-search",
            "Search",
            "The parent owns search state. Clear the query or search for Design, Website, or Mobile to show results.",
            container,
        )
    }

    fn render_custom_content<const SERVER: bool>(&self, act: &str) -> Html {
        let mut field = TextInput::new("empty-page-search", "Search pages…")
            .with_placeholder("Search pages…")
            .with_change(act.to_owned())
            .with_submit(act.to_owned())
            .with_utility_classes("kit-empty-search-input");
        if SERVER {
            field = field.with_action_state();
        }
        let mut group = InputGroup::new("empty-page-search-group", field)
            .with_utility_classes("kit-empty-page-search-box")
            .with_inline_start(InputGroup::addon_icon(
                "empty-page-search-icon",
                "Search",
                "/explorer-media/search.svg",
                16,
            ));
        if !self.page_query.is_empty() {
            let clear = Button::new("empty-page-search-clear", "Clear", act.to_owned())
                .with_face("×")
                .with_utility_classes("center-face kit-empty-inline-clear");
            let clear = if SERVER {
                clear.with_action_state()
            } else {
                clear
            };
            group = group.with_clear_action(clear);
        }
        let page_search = group.render_frame(self.page_query.clone(), true);

        let docs_link =
            link_button::<SERVER>("empty-read-docs", "Read the documentation", act).render(true);
        let extra = foundation_ui_runtime::html! {
            <Stack id="empty-custom-help-row" axis="horizontal" align="center" spacing="4" class="kit-empty-help-row">
                <Text id="empty-custom-help" class="kit-empty-help-text">{"Need help?"}</Text>
                {docs_link}
            </Stack>
        };

        let inner = Empty::new("empty-custom", "Looking for a project?")
            .with_description(
                "The page you're looking for doesn't exist. Try searching for another page.",
            )
            .with_content(page_search)
            .with_extra(extra)
            .with_header_classes("kit-empty-header")
            .with_title_classes("kit-empty-title")
            .with_description_classes("kit-empty-description")
            .with_content_classes("kit-empty-content-full")
            .with_extra_classes("kit-empty-extra")
            .render();

        section(
            "empty-custom",
            "Custom content",
            "An existing Input can live in EmptyContent, with rich supporting content beneath it.",
            inner,
        )
    }

    fn render_constrained<const SERVER: bool>(act: &str) -> Html {
        let media = Empty::icon_tile(
            "empty-constrained-tile",
            "empty-constrained-icon",
            "/explorer-media/inbox.svg",
            "Inbox",
            "kit-empty-icon-tile",
            "icon-tint kit-empty-tile-glyph",
        );
        let add = action_button::<SERVER>(
            "empty-add-shared-file",
            "添加文件…",
            act,
            "add-shared-file",
            "kit-empty-btn-outline kit-empty-btn-small",
        )
        .render(true);
        let inner = Empty::new("empty-constrained", "还没有共享文件")
            .with_media(media)
            .with_description("将文件添加到此项目后，团队成员就能在这里查看、讨论和继续编辑。较长的说明也应该完整显示。")
            .with_content(add)
            .with_dashed_border(true)
            .with_leading_aligned(true)
            .with_utility_classes("kit-empty-constrained-panel")
            .with_header_classes("kit-empty-header-leading")
            .with_title_classes("kit-empty-title-leading")
            .with_description_classes("kit-empty-description-leading")
            .with_content_classes("kit-empty-content-leading")
            .render();

        let wrapped = foundation_ui_runtime::html! {
            <Stack id="empty-constrained-wrap" align="center" class="kit-empty-constrained-wrap">
                {inner}
            </Stack>
        };

        section(
            "empty-constrained",
            "Constrained layout",
            "Refine each named slot independently. Long text wraps in this compact, leading-aligned panel.",
            wrapped,
        )
    }

    fn render_minimal() -> Html {
        let inner = Empty::new("empty-minimal", "No recent activity")
            .with_description("New activity will appear here.")
            .with_header_classes("kit-empty-header")
            .with_title_classes("kit-empty-title")
            .with_description_classes("kit-empty-description")
            .render();

        section(
            "empty-minimal",
            "Minimal",
            "Media and content slots are optional.",
            inner,
        )
    }

    fn render_dialog<const SERVER: bool>(kind: EmptyDialog, act: &str) -> Html {
        let close = Button::cancel("empty-dialog-close", "Close", act.to_owned())
            .with_value("dialog-close")
            .with_utility_classes("center-face kit-empty-btn-outline");
        let close = if SERVER {
            close.with_action_state()
        } else {
            close
        }
        .render(true);

        let body = foundation_ui_runtime::html! {
            <Stack spacing="12" class="kit-empty-dialog-body">
                <Text id="empty-dialog-title" class="kit-empty-dialog-title">{kind.title()}</Text>
                <Text id="empty-dialog-message" class="kit-empty-dialog-message">{kind.message()}</Text>
                <Stack axis="horizontal" class="kit-empty-dialog-footer">
                    {close}
                </Stack>
            </Stack>
        };
        Dialog::new("empty-dialog", kind.title())
            .with_utility_classes("kit-empty-dialog")
            .render(body)
    }

    fn render_legacy_controls<const SERVER: bool>(&self, ctx: &Ctx) -> Html {
        let empty = Empty::new(
            "empty-message",
            foundation_i18n::text!(ctx, "No saved files"),
        )
        .render();
        let add = sample_actions::button::<SERVER, Samples>(
            "Empty",
            "add-file",
            foundation_i18n::text!(ctx, "Add sample file"),
        )
        .render(true);
        let reset = sample_actions::button::<SERVER, Samples>(
            "Empty",
            "reset",
            foundation_i18n::text!(ctx, "Reset sample"),
        )
        .render(true);
        let current = self.legacy_added.then(|| {
            foundation_ui_runtime::html! {
                <Text id="empty-current-file" hidden="true">{"Project brief.pdf"}</Text>
            }
        });
        foundation_ui_runtime::html! {
            <Stack id="empty-workflow-controls" hidden="true">
                {empty}{add}{current}{reset}
            </Stack>
        }
    }
}

fn section(id: &str, heading: &str, description: &str, body: Html) -> Html {
    foundation_ui_runtime::html! {
        <Stack id={format!("{id}-section")} class="kit-empty-section" spacing="0">
            <Text id={format!("{id}-section-heading")} class="kit-empty-heading">{heading}</Text>
            <Text id={format!("{id}-section-description")} class="kit-empty-caption">{description}</Text>
            <Stack id={format!("{id}-section-frame")} class="kit-empty-frame" align="center">
                {body}
            </Stack>
        </Stack>
    }
}

fn hard_drive_marks() -> Vec<DrawingMark> {
    let p = |x: f32, y: f32| [x / 24.0, y / 24.0];
    let stroke_width = 2.0 / 24.0;
    vec![
        DrawingMark {
            name: "hard-drive-body".to_owned(),
            color: 0x1717_17FF,
            stroke_width,
            commands: vec![
                DrawingCommand::Move(p(2.212, 11.577)),
                DrawingCommand::Line(p(2.0, 12.473)),
                DrawingCommand::Line(p(2.0, 18.0)),
                DrawingCommand::Cubic(p(2.0, 19.105), p(2.895, 20.0), p(4.0, 20.0)),
                DrawingCommand::Line(p(20.0, 20.0)),
                DrawingCommand::Cubic(p(21.105, 20.0), p(22.0, 19.105), p(22.0, 18.0)),
                DrawingCommand::Line(p(22.0, 12.473)),
                DrawingCommand::Line(p(21.788, 11.577)),
                DrawingCommand::Line(p(18.55, 5.11)),
                DrawingCommand::Cubic(p(18.211, 4.431), p(17.519, 4.0), p(16.76, 4.0)),
                DrawingCommand::Line(p(7.24, 4.0)),
                DrawingCommand::Cubic(p(6.481, 4.0), p(5.789, 4.431), p(5.45, 5.11)),
                DrawingCommand::Close,
            ],
        },
        DrawingMark {
            name: "hard-drive-divider".to_owned(),
            color: 0x1717_17FF,
            stroke_width,
            commands: vec![
                DrawingCommand::Move(p(21.946, 12.013)),
                DrawingCommand::Line(p(2.054, 12.013)),
            ],
        },
        DrawingMark {
            name: "hard-drive-led-left".to_owned(),
            color: 0x1717_17FF,
            stroke_width,
            commands: vec![
                DrawingCommand::Move(p(6.0, 16.0)),
                DrawingCommand::Line(p(6.01, 16.0)),
            ],
        },
        DrawingMark {
            name: "hard-drive-led-right".to_owned(),
            color: 0x1717_17FF,
            stroke_width,
            commands: vec![
                DrawingCommand::Move(p(10.0, 16.0)),
                DrawingCommand::Line(p(10.01, 16.0)),
            ],
        },
    ]
}

fn action_button<const SERVER: bool>(
    name: &'static str,
    label: &'static str,
    action: &str,
    value: &'static str,
    classes: &'static str,
) -> Button {
    let button = Button::new(name, label, action.to_owned())
        .with_value(value)
        .with_utility_classes(format!("center-face {classes}"));
    if SERVER {
        button.with_action_state()
    } else {
        button
    }
}

fn link_button<const SERVER: bool>(
    name: &'static str,
    label: &'static str,
    action: &str,
) -> Button {
    let button = Button::new(name, label, action.to_owned())
        .with_utility_classes("center-face kit-empty-link")
        .as_link(DOCS_URL);
    if SERVER {
        button.with_action_state()
    } else {
        button
    }
}

fn render_refresh_notice<const SERVER: bool>(act: &str) -> Html {
    let mut stack = Notification::new("empty-refresh-notice-stack")
        .with_placement(NotificationPlacement::TopRight);
    let item = NotificationItem::new("empty-refresh-notice", NotificationKind::Info)
        .with_title("No new notifications")
        .with_close_action(act.to_owned(), "refresh-close");
    let _ = SERVER;
    stack.upsert_item(item);
    stack.render_stacks()
}
