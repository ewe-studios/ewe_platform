//! Render the Kit Diff gallery using `foundation_ui::components::diff::DiffView`.

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{
    action::{ActionError, ActionResult, Context as ActionContext, Interaction},
    view::template_types::Html,
};

use crate::{
    components::diff::{
        Annotation, DiffActionConfig, DiffCustomSubmenu, DiffSubmenu, DiffToolbarLabels, DiffView,
        DiffViewState, DiffWarning, Document as DiffDocument, File, Hunk, Pair, Side, Span,
    },
    stories::explorer::document::{input_error, Document},
};

use super::{control, field_action, sample_actions, Samples, Site, Update};

const SEARCH_ID: &str = "diff-search";
const COMMENT_INPUT_ID: &str = "diff-comment-input";
const COPY_ID: &str = "diff-copy";
const SWITCH_TINT_ID: &str = "diff-switch-tint";
const SWITCH_HOVER_ID: &str = "diff-switch-hover";
const SWITCH_WRAP_ID: &str = "diff-switch-wrap";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Example {
    #[default]
    PullRequest,
    AddedFile,
    DeletedFile,
    Unicode,
    LongLines,
    LargeFile,
    RenamedFile,
    MissingFinalNewline,
    FileMode,
    MergeConflict,
    SourceFile,
}

impl Example {
    const ALL: [Self; 11] = [
        Self::PullRequest,
        Self::AddedFile,
        Self::DeletedFile,
        Self::Unicode,
        Self::LongLines,
        Self::LargeFile,
        Self::RenamedFile,
        Self::MissingFinalNewline,
        Self::FileMode,
        Self::MergeConflict,
        Self::SourceFile,
    ];

    const fn label(self) -> &'static str {
        match self {
            Self::PullRequest => "Pull request",
            Self::AddedFile => "Added file",
            Self::DeletedFile => "Deleted file",
            Self::Unicode => "Unicode",
            Self::LongLines => "Long lines",
            Self::LargeFile => "Large file",
            Self::RenamedFile => "Renamed file",
            Self::MissingFinalNewline => "Missing final newline",
            Self::FileMode => "File mode",
            Self::MergeConflict => "Merge conflict",
            Self::SourceFile => "Source file",
        }
    }

    fn from_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }
}

/// Interactive story state wrapping [`DiffViewState`] with gallery sample selection.
#[derive(Debug)]
pub(super) struct Gallery {
    example: Example,
    state: DiffViewState,
}

impl Default for Gallery {
    fn default() -> Self {
        Self::for_example(Example::PullRequest)
    }
}

impl Gallery {
    fn for_example(example: Example) -> Self {
        let mut doc = build_document(example);
        doc.context = Some(3);
        Self {
            example,
            state: DiffViewState::new(doc),
        }
    }

    fn switch_example(&mut self, example: Example) {
        self.example = example;
        self.state.replace_document(build_document(example));
    }

    pub(super) fn change(&mut self, command: &str) -> Result<Update, ErrorTrace<ActionError>> {
        match command {
            "unchanged" => self.switch_example(Example::SourceFile),
            "reset" => *self = Self::default(),
            "sub-example" => self.state.toggle_submenu(DiffSubmenu::Custom),
            "warning-line-21" => {
                self.state.set_warning_notice(Some(
                    "2_u32.pow(attempt) overflows for attempts above 31".to_owned(),
                ));
            }
            "add-comment-21" => self.add_comment_21(),
            _ if command.starts_with("ex-") => {
                let rest = command.strip_prefix("ex-").expect("Checked prefix");
                let index = rest
                    .parse::<usize>()
                    .ok()
                    .and_then(Example::from_index)
                    .ok_or_else(|| input_error("Choose a valid diff example"))?;
                self.switch_example(index);
            }
            _ => {
                self.state
                    .apply_command(command)
                    .map_err(|err| input_error(err.message()))?;
            }
        }
        Ok(Update::Replace)
    }

    fn add_comment_21(&mut self) {
        let text = match self.state.doc.selection {
            Some(span) if span.file == 0 && span.side == Side::New && span.anchor != span.end => {
                let first = span.anchor.min(span.end);
                let last = span.anchor.max(span.end);
                format!("New comment on lines {first}–{last}.")
            }
            _ => "New comment on line 21.".to_owned(),
        };
        self.state.doc.notes.push(Annotation {
            span: Span {
                file: 0,
                side: Side::New,
                anchor: 21,
                end: 21,
            },
            text,
            resolved: false,
        });
    }

    pub(super) fn render<const SERVER: bool>(&self, ctx: &Ctx) -> Html {
        let actions = DiffActionConfig::new(
            sample_actions::action::<SERVER, Samples<SERVER>>(),
            field_action::<SERVER>(),
        )
        .with_command_value_prefix("Diff/")
        .with_attach_state(SERVER);

        let labels = DiffToolbarLabels {
            unified: foundation_i18n::text!(ctx, "Unified").into(),
            split: foundation_i18n::text!(ctx, "Split").into(),
            previous_change: foundation_i18n::text!(ctx, "Previous change").into(),
            next_change: foundation_i18n::text!(ctx, "Next change").into(),
            options: foundation_i18n::text!(ctx, "Options").into(),
            ..DiffToolbarLabels::default()
        };

        let example_submenu = DiffCustomSubmenu {
            command: "sub-example".into(),
            label: "Example".into(),
            items: Example::ALL
                .into_iter()
                .enumerate()
                .map(|(index, ex)| {
                    actions.menu_command(
                        &format!("ex-{index}"),
                        ex.label(),
                        Some(self.example == ex),
                    )
                })
                .collect(),
        };

        let example_title = foundation_ui_runtime::html! {
            <Text id="diff-example-name" class="co-heading">{self.example.label()}</Text>
        };
        let hidden_controls = Self::render_hidden_controls::<SERVER>(ctx);

        let mut view = DiffView::new("diff-gallery", actions)
            .with_mobile(crate::stories::explorer::document::is_mobile_platform(ctx))
            .with_toolbar_labels(labels)
            .with_custom_submenu(example_submenu)
            .with_header(example_title)
            .with_footer(hidden_controls)
            .with_show_file_status(self.example != Example::PullRequest)
            .with_comments_enabled(self.example == Example::PullRequest)
            .with_show_actions_bar(true)
            .with_horizontal_scroll(self.example == Example::LongLines)
            .with_conflict_labels("HEAD", "retry-backoff");

        if self.example == Example::PullRequest {
            view = view
                .with_line_id_override(0, 0, 3, Side::Old, "diff-line-1")
                .with_warning(DiffWarning {
                    file: 0,
                    side: Side::New,
                    line: 21,
                    command: "warning-line-21".into(),
                    label: "Possible overflow".into(),
                });
        }

        view.render(&self.state)
    }

    fn render_hidden_controls<const SERVER: bool>(ctx: &Ctx) -> Html {
        let mut unchanged = control::<SERVER>(
            "Diff",
            "unchanged",
            foundation_i18n::text!(ctx, "Load an unchanged file"),
        );
        unchanged.attributes.push(("hidden".into(), "true".into()));
        let mut reset =
            control::<SERVER>("Diff", "reset", foundation_i18n::text!(ctx, "Reset sample"));
        reset.attributes.push(("hidden".into(), "true".into()));
        foundation_ui_runtime::html! {
            <Stack id="diff-workflow-controls" hidden="true">
                {unchanged}{reset}
            </Stack>
        }
    }
}

pub(super) fn owns_field<T>(document: &Document, site: Site, event: &Interaction<T>) -> bool {
    [
        SEARCH_ID,
        COMMENT_INPUT_ID,
        COPY_ID,
        SWITCH_TINT_ID,
        SWITCH_HOVER_ID,
        SWITCH_WRAP_ID,
    ]
    .into_iter()
    .any(|name| site.owns(document, name, event))
}

pub(super) fn field<const SERVER: bool, T>(
    ctx: &ActionContext,
    document: &mut Document,
    event: &Interaction<T>,
) -> ActionResult {
    let site = Site::for_panel(document, "Diff")?;
    if matches!(event.event_name.as_str(), "input" | "change" | "submit")
        && site.owns(document, SEARCH_ID, event)
    {
        document
            .panel_state
            .messages
            .diff_gallery
            .state
            .set_query(event.input_value.clone());
        return site.replace::<SERVER>(ctx, document, "Diff");
    }
    if matches!(event.event_name.as_str(), "input" | "change" | "submit")
        && site.owns(document, COMMENT_INPUT_ID, event)
    {
        document
            .panel_state
            .messages
            .diff_gallery
            .state
            .set_comment_draft(event.input_value.clone());
        return site.replace::<SERVER>(ctx, document, "Diff");
    }
    if event.event_name == "change" {
        if site.owns(document, SWITCH_TINT_ID, event) {
            document
                .panel_state
                .messages
                .diff_gallery
                .state
                .toggle_tint_changed_lines();
            return site.replace::<SERVER>(ctx, document, "Diff");
        }
        if site.owns(document, SWITCH_HOVER_ID, event) {
            document
                .panel_state
                .messages
                .diff_gallery
                .state
                .toggle_highlight_hovered_line();
            return site.replace::<SERVER>(ctx, document, "Diff");
        }
        if site.owns(document, SWITCH_WRAP_ID, event) {
            document
                .panel_state
                .messages
                .diff_gallery
                .state
                .toggle_wrap_long_lines();
            return site.replace::<SERVER>(ctx, document, "Diff");
        }
    }
    if matches!(event.event_name.as_str(), "tap" | "click") && site.owns(document, COPY_ID, event) {
        return Ok(());
    }
    Err(input_error("Use a named diff control"))
}

fn build_document(example: Example) -> DiffDocument {
    match example {
        Example::PullRequest => pull_request_doc(),
        Example::AddedFile => DiffDocument::new(vec![added_retry_file()]),
        Example::DeletedFile => DiffDocument::new(vec![deleted_retry_file()]),
        Example::Unicode => DiffDocument::new(vec![unicode_file()]),
        Example::LongLines => DiffDocument::new(vec![long_lines_file()]),
        Example::LargeFile => DiffDocument::new(vec![large_file()]),
        Example::RenamedFile => DiffDocument::new(vec![renamed_file()]),
        Example::MissingFinalNewline => DiffDocument::new(vec![missing_newline_file()]),
        Example::FileMode => DiffDocument::new(vec![file_mode_file()]),
        Example::MergeConflict => DiffDocument::new(vec![merge_conflict_file()]),
        Example::SourceFile => DiffDocument::new(vec![source_file()]),
    }
}

fn pull_request_doc() -> DiffDocument {
    let mut modified = File::new(
        "src/retry.rs",
        vec![
            Hunk::new(
                9,
                9,
                "@@ -9,7 +9,7 @@ impl Default for RetryPolicy {",
                vec![
                    Pair::same("impl Default for RetryPolicy {"),
                    Pair::same("    fn default() -> Self {"),
                    Pair::same("        Self {"),
                    Pair::edit(
                        "            max_attempts: 3,",
                        "            max_attempts: 5,",
                    ),
                    Pair::same("            base_delay: Duration::from_millis(100),"),
                    Pair::same("        }"),
                    Pair::same("    }"),
                ],
            ),
            Hunk::new(
                18,
                18,
                "@@ -18,7 +18,7 @@ impl RetryPolicy {",
                vec![
                    Pair::same("impl RetryPolicy {"),
                    Pair::same("    /// Returns the delay before the next attempt."),
                    Pair::same("    pub fn delay(&self, attempt: u32) -> Duration {"),
                    Pair::edit(
                        "        self.base_delay * attempt",
                        "        self.base_delay * 2_u32.pow(attempt.min(6))",
                    ),
                    Pair::same("    }"),
                    Pair::same("}"),
                    Pair::same(""),
                ],
            ),
            Hunk::new(
                29,
                29,
                "@@ -29,4 +29,4 @@ impl RetryPolicy {",
                vec![
                    Pair::same("    /// Whether another request may be attempted."),
                    Pair::same("    pub fn can_retry(&self, attempt: u32) -> bool {"),
                    Pair::edit(
                        "        format!(\"{} attempts\", self.max_attempts)",
                        "        format!(\"Up to {} attempts\", self.max_attempts)",
                    ),
                    Pair::same("    }"),
                ],
            ),
        ],
    );
    "Modified".clone_into(&mut modified.status);

    let mut doc = DiffDocument::new(vec![
        modified,
        added_retry_file(),
        deleted_retry_file(),
        file_mode_file(),
    ]);
    doc.notes.push(Annotation {
        span: Span {
            file: 0,
            side: Side::New,
            anchor: 21,
            end: 21,
        },
        text: "Should callers be able to configure the 6.4-second delay cap?".to_owned(),
        resolved: false,
    });
    doc
}

fn added_retry_file() -> File {
    let mut file = File::new(
        "src/retry.rs",
        vec![Hunk::new(
            1,
            1,
            "@@ -0,0 +1,3 @@",
            vec![
                Pair::added("pub fn retry_delay(attempt: u32) -> u64 {"),
                Pair::added("    100 * 2_u64.pow(attempt.min(6))"),
                Pair::added("}"),
            ],
        )],
    );
    "Added".clone_into(&mut file.status);
    file
}

fn deleted_retry_file() -> File {
    let mut file = File::new(
        "src/legacy_retry.rs",
        vec![Hunk::new(
            1,
            1,
            "@@ -1,3 +0,0 @@",
            vec![
                Pair::Removed("pub fn retry_delay(_: u32) -> u64 {".to_owned()),
                Pair::Removed("    1000".to_owned()),
                Pair::Removed("}".to_owned()),
            ],
        )],
    );
    "Deleted".clone_into(&mut file.status);
    file
}

fn unicode_file() -> File {
    let mut file = File::new(
        "src/greeting.rs",
        vec![Hunk::new(
            1,
            1,
            "@@ -1,6 +1,6 @@",
            vec![
                Pair::edit("// Greeting for every visitor", "// 为每位访客生成问候"),
                Pair::same("pub fn greeting(name: &str) -> String {"),
                Pair::edit(
                    "\tformat!(\"Hello, {name} 👋\")",
                    "\tformat!(\"你好，{name} 🌏\")",
                ),
                Pair::same("}"),
                Pair::same(""),
                Pair::edit("// café: e\u{0301}, 中文，مرحبا", "// café: é, 中文，مرحبا"),
            ],
        )],
    );
    "Modified".clone_into(&mut file.status);
    file
}

fn long_lines_file() -> File {
    let prefix = "const ENDPOINT: &str = \"https://api.example.com/v1/changes?";
    let query = "scope=repository&".repeat(24);
    let mut file = File::new(
        "src/endpoint.rs",
        vec![Hunk::new(
            1,
            1,
            "@@ -1,1 +1,1 @@",
            vec![Pair::edit(
                format!("{prefix}{query}&limit=20\";"),
                format!("{prefix}{query}&limit=100\";"),
            )],
        )],
    );
    "Modified".clone_into(&mut file.status);
    file
}

fn large_file() -> File {
    let rows = (1..=5000)
        .map(|n| match n {
            2500 => Pair::edit(
                format!("entry_{n:04} = enabled"),
                format!("entry_{n:04} = pending"),
            ),
            40 | 4960 => Pair::edit(
                format!("entry_{n:04} = enabled"),
                format!("entry_{n:04} = disabled"),
            ),
            _ => Pair::same(format!("entry_{n:04} = enabled")),
        })
        .collect();
    let mut file = File::new(
        "config/features.conf",
        vec![Hunk::new(1, 1, "@@ -1,5000 +1,5000 @@", rows)],
    );
    "Modified".clone_into(&mut file.status);
    file
}

fn renamed_file() -> File {
    let mut file = File::new("src/retry.rs → src/retry_policy.rs", Vec::new());
    "Renamed".clone_into(&mut file.status);
    file.metadata = vec![
        "similarity index 100%".to_owned(),
        "rename from src/retry.rs".to_owned(),
        "rename to src/retry_policy.rs".to_owned(),
    ];
    file
}

fn missing_newline_file() -> File {
    let mut file = File::new(
        "config/review.conf",
        vec![Hunk::new(
            1,
            1,
            "@@ -0,0 +1,2 @@",
            vec![Pair::added("enabled=true"), Pair::added("limit=100")],
        )],
    );
    "Added".clone_into(&mut file.status);
    file.missing_newline = Some(Side::New);
    file
}

fn file_mode_file() -> File {
    let mut file = File::new("scripts/review.sh", Vec::new());
    "100644 to 100755".clone_into(&mut file.status);
    file.metadata = vec!["old mode 100644".to_owned(), "new mode 100755".to_owned()];
    file
}

fn merge_conflict_file() -> File {
    let mut file = File::new(
        "src/retry.rs",
        vec![Hunk::new(
            1,
            1,
            "@@ -1,2 +1,2 @@",
            vec![
                Pair::conflict("    max_attempts: 5,", "    max_attempts: 3,"),
                Pair::conflict(
                    "    base_delay: Duration::from_millis(100),",
                    "    base_delay: Duration::from_millis(250),",
                ),
            ],
        )],
    );
    "Conflicts".clone_into(&mut file.status);
    file
}

fn source_file() -> File {
    let lines = [
        "use std::time::Duration;",
        "",
        "/// How often a failed request is retried.",
        "pub struct RetryPolicy {",
        "    pub max_attempts: u32,",
        "    pub base_delay: Duration,",
        "}",
        "",
        "impl RetryPolicy {",
        "    /// Returns the delay before the next attempt.",
        "    pub fn delay(&self, attempt: u32) -> Duration {",
        "        self.base_delay * 2_u32.pow(attempt.min(6))",
        "    }",
        "}",
    ];
    let mut file = File::new(
        "src/retry.rs",
        vec![Hunk::new(
            1,
            1,
            "",
            lines.into_iter().map(Pair::same).collect(),
        )],
    );
    "Unchanged".clone_into(&mut file.status);
    file
}
