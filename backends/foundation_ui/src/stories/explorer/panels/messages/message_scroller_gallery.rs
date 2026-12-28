//! Render the seven Kit `MessageScroller` sections using `foundation_ui::components::messages`.

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{
    action::{ActionError, ActionRegistry, ActionResult, Context as ActionContext, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use crate::{
    components::{
        messages::{Bubble, BubbleAlignment, MessageScroller, MessageScrollerRow},
        navigation::{Separator, SeparatorAxis},
        overlays::Tooltip,
        Button, TextInput,
    },
    stories::explorer::document::{input_error, with_state, Document},
};

use super::{sample_actions, Samples, Site, Update};

const INPUT_ID: &str = "ms-conv-input";

const CONVERSATION_SCRIPT: [(bool, &str); 8] = [
    (
        true,
        "I'm building a chat for our app and the scroll behavior is driving me nuts. Every time the AI streams a reply, the whole thread jumps around.",
    ),
    (
        false,
        "That's the classic streaming scroll problem. Render the rows with MessageScroller — it follows the tail while the reader sits at the live edge, so streamed tokens land in place instead of shoving the thread around.",
    ),
    (
        true,
        "Okay, but what happens when someone scrolls up to re-read an older answer? I don't want to yank them back down.",
    ),
    (
        false,
        "You won't. Scrolling up releases tail following, so the reading position is preserved while new rows keep arriving below.\n\nA jump-to-latest button appears once the reader leaves the tail; one click returns to the newest row and resumes following.",
    ),
    (
        true,
        "And loading older history when they reach the top?",
    ),
    (
        false,
        "prepend inserts the earlier rows while the row the reader is on stays anchored in place — no jump to the top, no lost context.",
    ),
    (
        true,
        "Last one — does it handle rows that change height while streaming?",
    ),
    (
        false,
        "Yes. Remeasure just the growing row and the list keeps its anchor, so streamed markdown, images, and expanding content stay stable.",
    ),
];

const STREAM_RESPONSE_TEXT: &str = "The virtual list follows new content while you remain at the live edge. Scroll upward during this response and your reading position stays in place until you choose to return to the latest message.";
const STREAM_EXPANDED_TEXT: &str = "\n\nExpanded details demonstrate how images, Markdown, and progressive content can change an existing row without replacing its identity.";

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum StreamStage {
    #[default]
    Idle,
    Streaming,
    Finished,
    Expanded,
}

#[derive(Debug)]
pub(super) struct Gallery {
    conv: MessageScroller,
    conv_next_id: usize,
    conv_prepend_count: usize,
    conv_draft: String,
    stream: MessageScroller,
    stream_stage: StreamStage,
    stream_words: usize,
    stream_reply_id: usize,
    stream_text: String,
    history: MessageScroller,
    history_batches: usize,
    jump: MessageScroller,
    empty_has_message: bool,
    custom: MessageScroller,
    app: MessageScroller,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            conv: initial_conv(),
            conv_next_id: 9,
            conv_prepend_count: 0,
            conv_draft: String::new(),
            stream: initial_stream(),
            stream_stage: StreamStage::Idle,
            stream_words: 0,
            stream_reply_id: 0,
            stream_text: String::new(),
            history: preview_scroller("ms-history-list", 14, false),
            history_batches: 0,
            jump: preview_scroller("ms-jump-list", 18, false),
            empty_has_message: false,
            custom: preview_scroller("ms-custom-list", 18, true),
            app: preview_scroller("ms-app-list", 18, false),
        }
    }
}

fn preview_text(index: usize) -> String {
    if matches!(index, 1 | 5 | 9 | 13 | 17) {
        format!("Message {index} wraps across more than one line to keep virtual-row measurement realistic.")
    } else {
        format!("Conversation message {index}")
    }
}

fn sent_row(key: String, text: String, spaced: bool) -> MessageScrollerRow {
    let class = if spaced {
        "ms-row-sent-spaced"
    } else {
        "ms-row-sent"
    };
    let bubble = Bubble::new(format!("{key}-bubble"), text)
        .class("bubble-surface bubble-muted")
        .with_alignment(BubbleAlignment::Outgoing)
        .render();
    let row = foundation_ui_runtime::html! {
        <Stack id={key.clone()} class={class}>{bubble}</Stack>
    };
    MessageScrollerRow::custom(key, row)
}

fn recv_row(key: String, text: String, spaced: bool) -> MessageScrollerRow {
    let class = if spaced {
        "ms-row-recv-spaced"
    } else {
        "ms-row-recv"
    };
    let row = foundation_ui_runtime::html! {
        <Stack id={key.clone()} class={class}>
            <Text id={format!("{key}-text")} class="ms-recv-text">{text}</Text>
        </Stack>
    };
    MessageScrollerRow::custom(key, row)
}

fn preview_row(prefix: &str, index: usize, spaced: bool) -> MessageScrollerRow {
    let key = format!("{prefix}-row-{index}");
    let text = preview_text(index);
    if index.is_multiple_of(3) {
        sent_row(key, text, spaced)
    } else {
        recv_row(key, text, spaced)
    }
}

fn initial_conv() -> MessageScroller {
    let rows = CONVERSATION_SCRIPT
        .iter()
        .enumerate()
        .map(|(idx, (sent, text))| {
            let key = format!("ms-conv-msg-{}", idx + 1);
            if *sent {
                sent_row(key, (*text).to_owned(), false)
            } else {
                recv_row(key, (*text).to_owned(), false)
            }
        });
    let mut scroller = MessageScroller::from_rows("ms-conv-list", rows)
        .with_scroll_classes("ms-chat-scroll");
    let divider = Separator::new("ms-conv-unread-divider", SeparatorAxis::Horizontal, false)
        .with_utility_classes("ms-unread-divider")
        .with_label_name("ms-conv-unread-label")
        .with_label_classes("ms-unread-label")
        .render(Some("Unread".into()));
    scroller.insert_row_before(
        "ms-conv-msg-5",
        MessageScrollerRow::custom("ms-conv-unread-divider", divider),
    );
    scroller.jump_to_end();
    scroller
}

fn initial_stream() -> MessageScroller {
    let mut rows: Vec<MessageScrollerRow> = (1..=6)
        .map(|index| preview_row("ms-stream", index, false))
        .collect();
    rows.push(sent_row(
        "ms-stream-question".to_owned(),
        "How does streaming preserve my position?".to_owned(),
        false,
    ));
    let mut scroller =
        MessageScroller::from_rows("ms-stream-list", rows).with_scroll_classes("ms-scroll-area");
    scroller.jump_to_end();
    scroller
}

fn preview_scroller(name: &'static str, count: usize, spaced: bool) -> MessageScroller {
    let prefix = name.trim_end_matches("-list");
    let rows = (1..=count).map(|index| preview_row(prefix, index, spaced));
    let mut scroller = MessageScroller::from_rows(name, rows).with_scroll_classes("ms-scroll-area");
    scroller.jump_to_end();
    scroller
}

impl Gallery {
    pub(super) fn change(&mut self, command: &str) -> Result<Update, ErrorTrace<ActionError>> {
        if self.change_conv(command) || self.change_stream(command) || self.change_secondary(command)
        {
            return Ok(Update::Replace);
        }
        Err(input_error("Choose a visible MessageScroller command"))
    }

    fn change_conv(&mut self, command: &str) -> bool {
        match command {
            "conv-append" => {
                let id = self.conv_next_id;
                self.conv_next_id += 1;
                let key = format!("ms-conv-msg-{id}");
                let text = format!("New message {id}");
                let row = if id.is_multiple_of(3) {
                    sent_row(key, text, false)
                } else {
                    recv_row(key, text, false)
                };
                self.conv.append_row(row);
            }
            "conv-prepend" => {
                let base = self.conv_prepend_count * 5;
                self.conv_prepend_count += 1;
                for offset in (1..=5).rev() {
                    let n = base + offset;
                    let key = format!("ms-conv-earlier-{n}");
                    let text = format!("Earlier history {n}");
                    let row = if n % 2 == 1 {
                        sent_row(key, text, false)
                    } else {
                        recv_row(key, text, false)
                    };
                    self.conv.prepend_row(row);
                }
            }
            "conv-unread" => {
                self.conv.jump_to_key("ms-conv-unread-divider");
            }
            "conv-send" => {
                if !self.conv_draft.trim().is_empty() {
                    let id = self.conv_next_id;
                    self.conv_next_id += 1;
                    let text = std::mem::take(&mut self.conv_draft);
                    self.conv
                        .append_row(sent_row(format!("ms-conv-msg-{id}"), text, false));
                }
            }
            "conv-reset" => {
                self.conv = initial_conv();
                self.conv_next_id = 9;
                self.conv_prepend_count = 0;
            }
            "conv-jump" => {
                self.conv.jump_to_end();
            }
            _ => return false,
        }
        true
    }

    fn change_stream(&mut self, command: &str) -> bool {
        match command {
            "stream-start" => {
                if self.stream_stage != StreamStage::Streaming {
                    self.stream_reply_id += 1;
                    self.stream_stage = StreamStage::Streaming;
                    self.stream_words = 0;
                    self.stream_text = String::from("Preparing response…");
                    let key = format!("ms-stream-reply-{}", self.stream_reply_id);
                    self.stream
                        .append_row(recv_row(key, self.stream_text.clone(), false));
                }
            }
            "stream-step" => {
                if self.stream_stage == StreamStage::Streaming {
                    let words: Vec<&str> = STREAM_RESPONSE_TEXT.split(' ').collect();
                    if self.stream_words < words.len() {
                        self.stream_words += 1;
                        self.stream_text = words[..self.stream_words].join(" ");
                        let key = format!("ms-stream-reply-{}", self.stream_reply_id);
                        let row = recv_row(key.clone(), self.stream_text.clone(), false);
                        self.stream.update_row(&key, row_html(row));
                    }
                    if self.stream_words >= words.len() {
                        self.stream_stage = StreamStage::Finished;
                    }
                }
            }
            "stream-stop" => {
                if self.stream_stage == StreamStage::Streaming {
                    self.stream_stage = StreamStage::Finished;
                }
            }
            "stream-expand" => {
                if self.stream_stage == StreamStage::Finished {
                    self.stream_stage = StreamStage::Expanded;
                    self.stream_text.push_str(STREAM_EXPANDED_TEXT);
                    let key = format!("ms-stream-reply-{}", self.stream_reply_id);
                    let row = recv_row(key.clone(), self.stream_text.clone(), false);
                    self.stream.update_row(&key, row_html(row));
                }
            }
            "stream-reset" => {
                self.stream = initial_stream();
                self.stream_stage = StreamStage::Idle;
                self.stream_words = 0;
                self.stream_text.clear();
            }
            "stream-jump" => {
                self.stream.jump_to_end();
            }
            _ => return false,
        }
        true
    }

    fn change_secondary(&mut self, command: &str) -> bool {
        match command {
            "history-load" => {
                let base = self.history_batches * 5;
                self.history_batches += 1;
                for offset in (1..=5).rev() {
                    let n = base + offset;
                    let key = format!("ms-history-earlier-{n}");
                    let text = format!("Earlier saved message {n}");
                    let row = if n % 2 == 1 {
                        sent_row(key, text, false)
                    } else {
                        recv_row(key, text, false)
                    };
                    self.history.prepend_row(row);
                }
            }
            "history-oldest" => {
                self.history.jump_to_index(0);
            }
            "history-jump" => {
                self.history.jump_to_end();
            }
            "jump-first" => {
                self.jump.jump_to_index(0);
            }
            "jump-9" => {
                self.jump.jump_to_index(8);
            }
            "jump-latest" | "jump-arrow" => {
                self.jump.jump_to_end();
            }
            "empty-toggle" => {
                self.empty_has_message = !self.empty_has_message;
            }
            "custom-reveal" => {
                self.custom.jump_to_index(0);
            }
            "custom-jump" => {
                self.custom.jump_to_end();
            }
            "app-first" => {
                self.app.jump_to_index(0);
            }
            "app-latest" => {
                self.app.jump_to_end();
            }
            _ => return false,
        }
        true
    }

    pub(super) fn render<const SERVER: bool>(&self, _ctx: &Ctx) -> Html {
        let vp_action = viewport_action::<SERVER>();
        let sections = vec![
            section(
                1,
                "Conversation",
                "Scroll upward, append a row, jump to unread, or prepend history to exercise each behavior.",
                self.render_conversation::<SERVER>(&vp_action),
            ),
            section(
                2,
                "Streaming responses",
                "Append one assistant response, grow its text progressively, and remeasure only that row.",
                self.render_streaming::<SERVER>(&vp_action),
            ),
            section(
                3,
                "Loading earlier messages",
                "Prepend history without disturbing the currently visible message anchor.",
                self.render_history::<SERVER>(&vp_action),
            ),
            section(
                4,
                "Jumping to messages",
                "Applications resolve stable message IDs to their current row indices.",
                self.render_jumping::<SERVER>(&vp_action),
            ),
            section(
                5,
                "Empty conversation",
                "The application owns empty states and switches to a virtual list when data arrives.",
                self.render_empty::<SERVER>(),
            ),
            section(
                6,
                "Custom jump button",
                "Change the built-in button, transition, tooltip, list spacing, and row styles.",
                self.render_custom::<SERVER>(&vp_action),
            ),
            section(
                7,
                "Application-owned controls",
                "Disable built-in chrome and place the jump action wherever the product needs it.",
                self.render_application::<SERVER>(&vp_action),
            ),
        ];
        foundation_ui_runtime::html! {
            <Stack id="message-scroller-gallery" class="example-block" spacing="24">{sections}</Stack>
        }
    }

    fn render_conversation<const SERVER: bool>(&self, vp_action: &str) -> Html {
        let append = outline_btn::<SERVER>("conv-append", "Append");
        let prepend = outline_btn::<SERVER>("conv-prepend", "Prepend history");
        let unread = outline_btn::<SERVER>("conv-unread", "Scroll to unread");

        let reset_icon = Button::icon_asset(
            "ms-conv-reset-icon",
            "/explorer-media/rotate-cw.svg",
            14,
            "icon-tint bubble-ink",
        );
        let reset_btn = sample_actions::button::<SERVER, Samples<SERVER>>(
            "MessageScroller",
            "conv-reset",
            "Reset conversation",
        )
        .with_utility_classes("ms-reset-icon-btn")
        .render_with_content(reset_icon, true);
        let reset_tipped = Tooltip::new("ms-conv-reset-tip", "Reset conversation")
            .with_desktop_trigger()
            .render(Some(reset_btn));

        let list = self
            .conv
            .clone()
            .with_viewport_action(vp_action.to_owned())
            .render();
        let jump_slot = foundation_ui_runtime::html! {
            <Stack id="ms-conv-jump-slot" class="ms-jump-wrap">
                {self.conv.is_scrolled_up().then(|| default_jump::<SERVER>("conv-jump"))}
            </Stack>
        };

        let mut input = TextInput::new(INPUT_ID, "Write a message...")
            .with_placeholder("Write a message...")
            .with_change(super::field_action::<SERVER>())
            .with_submit(super::field_action::<SERVER>());
        if SERVER {
            input = input.with_action_state();
        }
        let input_node = sample_actions::with_class(
            input.render(self.conv_draft.clone()),
            "ms-composer-input",
        );
        let send_icon = Button::icon_asset(
            "ms-conv-send-icon",
            "/explorer-media/arrow-up.svg",
            16,
            "icon-tint",
        );
        let send_btn = sample_actions::button::<SERVER, Samples<SERVER>>(
            "MessageScroller",
            "conv-send",
            "Send",
        )
        .with_utility_classes("ms-send-btn")
        .render_with_content(send_icon, true);
        let send_tipped = Tooltip::new("ms-conv-send-tip", "Send")
            .with_desktop_trigger()
            .render(Some(send_btn));

        let status = format!(
            "Following tail: {} · Scrolled up: {}",
            self.conv.is_following_tail(),
            self.conv.is_scrolled_up()
        );

        foundation_ui_runtime::html! {
            <Stack align="center" spacing="12" class="ms-section-col">
                <Stack axis="horizontal" align="center" spacing="8">{append}{prepend}{unread}</Stack>
                <Stack id="ms-conv-card" class="ms-chat-card" spacing="0">
                    <Stack id="ms-conv-header" axis="horizontal" align="center" class="ms-chat-header">
                        <Stack class="att-content" spacing="2">
                            <Text id="ms-conv-title" class="ms-chat-title">{"New Chat"}</Text>
                            <Text id="ms-conv-subtitle" class="ms-chat-subtitle">{"How can I help you today?"}</Text>
                        </Stack>
                        {reset_tipped}
                    </Stack>
                    <Stack id="ms-conv-viewport" class="ms-chat-viewport" spacing="0">
                        {list}
                        {jump_slot}
                    </Stack>
                    <Stack id="ms-conv-composer-wrap" class="ms-composer-wrap" spacing="0">
                        <Stack id="ms-conv-composer" class="ms-composer" spacing="8">
                            {input_node}
                            <Stack axis="horizontal" align="end">
                                <Stack class="att-content"/>
                                {send_tipped}
                            </Stack>
                        </Stack>
                    </Stack>
                </Stack>
                <Text id="ms-conv-status" class="ms-status">{status}</Text>
            </Stack>
        }
    }

    fn render_streaming<const SERVER: bool>(&self, vp_action: &str) -> Html {
        let streaming = self.stream_stage == StreamStage::Streaming;
        let can_expand = matches!(
            self.stream_stage,
            StreamStage::Finished | StreamStage::Expanded
        );
        let start = sample_actions::button::<SERVER, Samples<SERVER>>(
            "MessageScroller",
            "stream-start",
            "Stream response",
        )
        .with_utility_classes("hc-outline-btn")
        .render(!streaming);
        let stop = sample_actions::button::<SERVER, Samples<SERVER>>(
            "MessageScroller",
            "stream-stop",
            "Stop",
        )
        .with_utility_classes("hc-outline-btn")
        .render(streaming);
        let expand = sample_actions::button::<SERVER, Samples<SERVER>>(
            "MessageScroller",
            "stream-expand",
            "Expand response",
        )
        .with_utility_classes("hc-outline-btn")
        .render(can_expand);
        let reset = sample_actions::button::<SERVER, Samples<SERVER>>(
            "MessageScroller",
            "stream-reset",
            "Reset",
        )
        .with_utility_classes("ms-ghost-btn")
        .render(true);

        let clock = streaming.then(|| {
            let tick = sample_actions::button::<SERVER, Samples<SERVER>>(
                "MessageScroller",
                "stream-step",
                "Step",
            )
            .with_utility_classes("progress-step")
            .render(true);
            let clock_id = format!("ms-stream-clock-{}-{}", self.stream_reply_id, self.stream_words);
            foundation_ui_runtime::html! {
                <Stack id={clock_id} class="progress-interval-ms-110">{tick}</Stack>
            }
        });

        let list = self
            .stream
            .clone()
            .with_viewport_action(vp_action.to_owned())
            .render();
        let jump_slot = foundation_ui_runtime::html! {
            <Stack id="ms-stream-jump-slot" class="ms-jump-wrap">
                {self.stream.is_scrolled_up().then(|| default_jump::<SERVER>("stream-jump"))}
            </Stack>
        };
        let status = if streaming {
            "Streaming · existing row is remeasured as each token arrives"
        } else {
            "Idle · scroll upward before streaming to preserve reading position"
        };

        foundation_ui_runtime::html! {
            <Stack align="center" spacing="12" class="ms-section-col">
                <Stack axis="horizontal" align="center" spacing="8" class="hc-wrap">{start}{stop}{expand}{reset}{clock}</Stack>
                <Stack id="ms-stream-box" class="ms-preview-box">
                    {list}
                    {jump_slot}
                </Stack>
                <Text id="ms-stream-status" class="ms-status">{status}</Text>
            </Stack>
        }
    }

    fn render_history<const SERVER: bool>(&self, vp_action: &str) -> Html {
        let load = outline_btn::<SERVER>("history-load", "Load five earlier");
        let oldest = outline_btn::<SERVER>("history-oldest", "Scroll to oldest");
        let list = self
            .history
            .clone()
            .with_viewport_action(vp_action.to_owned())
            .render();
        let jump_slot = foundation_ui_runtime::html! {
            <Stack id="ms-history-jump-slot" class="ms-jump-wrap">
                {self.history.is_scrolled_up().then(|| default_jump::<SERVER>("history-jump"))}
            </Stack>
        };
        foundation_ui_runtime::html! {
            <Stack align="center" spacing="12" class="ms-section-col">
                <Stack axis="horizontal" align="center" spacing="8">{load}{oldest}</Stack>
                <Stack id="ms-history-box" class="ms-preview-box">
                    {list}
                    {jump_slot}
                </Stack>
            </Stack>
        }
    }

    fn render_jumping<const SERVER: bool>(&self, vp_action: &str) -> Html {
        let first = outline_btn::<SERVER>("jump-first", "First message");
        let ninth = outline_btn::<SERVER>("jump-9", "Message 9");
        let latest = outline_btn::<SERVER>("jump-latest", "Latest");
        let list = self
            .jump
            .clone()
            .with_viewport_action(vp_action.to_owned())
            .render();
        let jump_slot = foundation_ui_runtime::html! {
            <Stack id="ms-jump-jump-slot" class="ms-jump-wrap">
                {self.jump.is_scrolled_up().then(|| default_jump::<SERVER>("jump-arrow"))}
            </Stack>
        };
        foundation_ui_runtime::html! {
            <Stack align="center" spacing="12" class="ms-section-col">
                <Stack axis="horizontal" align="center" spacing="8">{first}{ninth}{latest}</Stack>
                <Stack id="ms-jump-box" class="ms-preview-box">
                    {list}
                    {jump_slot}
                </Stack>
            </Stack>
        }
    }

    fn render_empty<const SERVER: bool>(&self) -> Html {
        let label = if self.empty_has_message {
            "Clear conversation"
        } else {
            "Add first message"
        };
        let toggle = outline_btn::<SERVER>("empty-toggle", label);
        let body = if self.empty_has_message {
            let row = sent_row(
                "ms-empty-row-1".to_owned(),
                "A first message replaces the application-owned empty state.".to_owned(),
                false,
            );
            let list = MessageScroller::from_rows("ms-empty-list", [row])
                .with_scrollbar(false)
                .with_scroll_classes("ms-scroll-area")
                .render();
            foundation_ui_runtime::html! {
                <Stack id="ms-empty-box" class="ms-empty-box ms-empty-filled">{list}</Stack>
            }
        } else {
            foundation_ui_runtime::html! {
                <Stack id="ms-empty-box" class="ms-empty-box" spacing="4">
                    <Text id="ms-empty-title" class="hc-card-title">{"No messages yet"}</Text>
                    <Text id="ms-empty-subtitle" class="hc-card-body">{"Send a message to start the conversation"}</Text>
                </Stack>
            }
        };
        foundation_ui_runtime::html! {
            <Stack align="center" spacing="12" class="ms-section-col">
                {toggle}
                {body}
            </Stack>
        }
    }

    fn render_custom<const SERVER: bool>(&self, vp_action: &str) -> Html {
        let reveal = outline_btn::<SERVER>("custom-reveal", "Reveal jump button");
        let status = if self.custom.is_scrolled_up() {
            "Visible"
        } else {
            "Hidden"
        };
        let list = self
            .custom
            .clone()
            .with_viewport_action(vp_action.to_owned())
            .render();
        let jump_slot = foundation_ui_runtime::html! {
            <Stack id="ms-custom-jump-slot" class="ms-jump-wrap">
                {self.custom.is_scrolled_up().then(custom_jump::<SERVER>)}
            </Stack>
        };
        foundation_ui_runtime::html! {
            <Stack align="center" spacing="12" class="ms-section-col">
                <Stack axis="horizontal" align="center" spacing="8">
                    {reveal}
                    <Text id="ms-custom-status" class="ms-status">{status}</Text>
                </Stack>
                <Stack id="ms-custom-box" class="ms-preview-box">
                    {list}
                    {jump_slot}
                </Stack>
            </Stack>
        }
    }

    fn render_application<const SERVER: bool>(&self, vp_action: &str) -> Html {
        let first = outline_btn::<SERVER>("app-first", "Scroll to first");
        let latest = sample_actions::button::<SERVER, Samples<SERVER>>(
            "MessageScroller",
            "app-latest",
            "Jump to latest",
        )
        .with_utility_classes("hc-outline-btn")
        .render(self.app.is_scrolled_up());
        let list = self
            .app
            .clone()
            .with_scrollbar(false)
            .with_viewport_action(vp_action.to_owned())
            .render();
        foundation_ui_runtime::html! {
            <Stack align="center" spacing="12" class="ms-section-col">
                <Stack axis="horizontal" align="center" spacing="8">{first}{latest}</Stack>
                <Stack id="ms-app-box" class="ms-preview-box">{list}</Stack>
            </Stack>
        }
    }
}

fn row_html(row: MessageScrollerRow) -> Html {
    MessageScroller::from_rows("tmp", [row])
        .render()
        .children
        .into_iter()
        .next()
        .expect("single row")
}

fn section(index: usize, heading: &'static str, caption: &'static str, body: Html) -> Html {
    foundation_ui_runtime::html! {
        <Stack class="example-block" spacing="0">
            <Text id={format!("ms-heading-{index}")} class="att-heading">{heading}</Text>
            <Text id={format!("ms-caption-{index}")} class="att-caption">{caption}</Text>
            <Stack id={format!("ms-frame-{index}")} class="att-frame" align="center">
                {body}
            </Stack>
        </Stack>
    }
}

fn outline_btn<const SERVER: bool>(command: &'static str, label: &'static str) -> Html {
    sample_actions::button::<SERVER, Samples<SERVER>>("MessageScroller", command, label)
        .with_utility_classes("hc-outline-btn")
        .render(true)
}

fn default_jump<const SERVER: bool>(command: &'static str) -> Html {
    let icon = Button::icon_asset(
        format!("ms-{command}-icon"),
        "/explorer-media/arrow-down.svg",
        14,
        "icon-tint bubble-ink",
    );
    let btn = sample_actions::button::<SERVER, Samples<SERVER>>(
        "MessageScroller",
        command,
        "Jump to latest",
    )
    .with_utility_classes("ms-jump-btn")
    .render_with_content(icon, true);
    Tooltip::new(format!("ms-{command}-tip"), "Jump to latest")
        .with_desktop_trigger()
        .render(Some(btn))
}

fn custom_jump<const SERVER: bool>() -> Html {
    let icon = Button::icon_asset(
        "ms-custom-jump-icon",
        "/explorer-media/arrow-down.svg",
        14,
        "icon-tint bubble-ink",
    );
    let face = Button::icon_content(
        Some(icon),
        foundation_ui_runtime::html! { <Text>{"Latest"}</Text> },
        None,
        "4",
        "",
    );
    let btn = sample_actions::button::<SERVER, Samples<SERVER>>(
        "MessageScroller",
        "custom-jump",
        "Return to the latest message",
    )
    .with_utility_classes("ms-custom-jump-btn")
    .render_with_content(face, true);
    Tooltip::new("ms-custom-jump-tip", "Return to the latest message")
        .with_desktop_trigger()
        .render(Some(btn))
}

pub(super) fn owns_field<T>(
    document: &Document,
    site: Site,
    event: &Interaction<T>,
) -> bool {
    site.owns(document, INPUT_ID, event)
}

pub(super) fn field<const SERVER: bool, T>(
    ctx: &ActionContext,
    document: &mut Document,
    event: &Interaction<T>,
) -> ActionResult {
    let site = Site::for_panel(document, "MessageScroller")?;
    let gallery = &mut document.panel_state.messages.scroller_gallery;
    match event.event_name.as_str() {
        "change" => {
            gallery.conv_draft.clone_from(&event.input_value);
            Ok(())
        }
        "submit" => {
            gallery.conv_draft.clone_from(&event.input_value);
            gallery.change("conv-send")?;
            site.replace::<SERVER>(ctx, document, "MessageScroller")
        }
        _ => Err(input_error("Edit or submit the MessageScroller draft")),
    }
}

struct LocalViewport;
struct ServerViewport;

#[foundation_ui_runtime::view_defaults(name = "scroll_explorer_message_scroller")]
impl RenderPlatform for LocalViewport {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "Viewport state updates immediately"
    )]
    async fn web(&self, ctx: &ActionContext, event: Interaction<()>) -> ActionResult {
        viewport::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerViewport {
    type State = String;
    type Input = String;
    const NAME: &'static str = "scroll_explorer_message_scroller";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "Viewport state updates immediately"
    )]
    async fn web(&self, ctx: &ActionContext, event: Interaction<String>) -> ActionResult {
        viewport::<true, _>(ctx, &event.state, &event)
    }
}

fn viewport<const SERVER: bool, T>(
    ctx: &ActionContext,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    if event.event_name != "viewport" {
        return Err(input_error("Scroll a registered MessageScroller list"));
    }
    let scrolled_up = match event.input_value.as_str() {
        "up" => true,
        "tail" => false,
        _ => return Err(input_error("Report a valid scroll tail state")),
    };
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "MessageScroller")?;
        let owns = |name: &str| site.owns(document, name, event);
        let which = if owns("ms-conv-list") {
            0
        } else if owns("ms-stream-list") {
            1
        } else if owns("ms-history-list") {
            2
        } else if owns("ms-jump-list") {
            3
        } else if owns("ms-custom-list") {
            4
        } else if owns("ms-app-list") {
            5
        } else {
            return Err(input_error("Scroll a mounted MessageScroller list"));
        };
        let gallery = &mut document.panel_state.messages.scroller_gallery;
        let (target_slot, status_id) = match which {
            0 => {
                gallery.conv.set_scrolled_up(scrolled_up);
                (Some("ms-conv-jump-slot"), Some("ms-conv-status"))
            }
            1 => {
                gallery.stream.set_scrolled_up(scrolled_up);
                (Some("ms-stream-jump-slot"), None)
            }
            2 => {
                gallery.history.set_scrolled_up(scrolled_up);
                (Some("ms-history-jump-slot"), None)
            }
            3 => {
                gallery.jump.set_scrolled_up(scrolled_up);
                (Some("ms-jump-jump-slot"), None)
            }
            4 => {
                gallery.custom.set_scrolled_up(scrolled_up);
                (Some("ms-custom-jump-slot"), Some("ms-custom-status"))
            }
            _ => {
                gallery.app.set_scrolled_up(scrolled_up);
                (None, Some("ms-app-latest"))
            }
        };
        if let Some(slot) = target_slot {
            crate::stories::explorer::catalog::replace_sample_target::<SERVER>(
                ctx,
                document,
                "MessageScroller",
                site,
                slot,
            )?;
        }
        if let Some(status) = status_id {
            site.refresh::<SERVER>(ctx, document, "MessageScroller", &[status])?;
        }
        Ok(())
    })?
}

fn viewport_action<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerViewport, String>()
    } else {
        typed_action_reference::<LocalViewport, String>()
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerViewport)
    } else {
        actions.register(LocalViewport)
    }
}
