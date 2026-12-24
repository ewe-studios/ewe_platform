//! Present rows in their original groups, even after filtering.
use super::{button, disabled, entries, group, icon, text, Html, Palette, STOCKS};

impl Palette {
    pub(super) fn results<const SERVER: bool>(&self, key: &str, active: bool) -> Html {
        let mut items = Vec::new();
        let mut previous = None;
        let base = format!("command-{key}");
        for i in self.matches(key) {
            let (section, _, title) = group(key, i);
            if previous != Some(section)
                && !title.is_empty()
                && (key != "stock" || self.query.trim().is_empty())
            {
                if previous.is_some() {
                    items.push(foundation_ui_runtime::html!{<Stack class="command-rule command-separator"/>});
                }
                items.push(text(
                    &format!("{base}-group-{section}"),
                    title,
                    "command-muted command-group",
                ));
                previous = Some(section);
            }
            items.push(self.row::<SERVER>(key, i, active));
        }
        if items.is_empty() && !self.pending {
            let label = if key == "stock" {
                items.push(icon("command-stock-empty-icon", "search", 32));
                "No stock found."
            } else {
                "No results found."
            };
            items.push(text(&format!("{base}-empty"), label, "command-muted"));
            return foundation_ui_runtime::html! {<Stack align="center" spacing="8" class="kit-combo-empty">{items}</Stack>};
        }
        let id = format!("{base}-results");
        match key {
            "scrollable" => {
                foundation_ui_runtime::html! {<Scroll id={id} class="choice-fixed-results reveal-tab-focus command-list command-scroll follow-selected-row" spacing="0">{items}</Scroll>}
            }
            "stock" => {
                foundation_ui_runtime::html! {<Scroll id="command-stock-list" class="choice-fixed-results reveal-tab-focus command-list command-quotes follow-selected-row" spacing="0">{items}</Scroll>}
            }
            _ => {
                foundation_ui_runtime::html! {<Stack id={id} class="command-list" spacing="0">{items}</Stack>}
            }
        }
    }
    fn row<const SERVER: bool>(&self, key: &str, i: usize, active: bool) -> Html {
        let id = format!("command-{key}-row-{i}");
        let enabled = !disabled(key, i);
        let chosen = enabled && i == self.cursor;
        let selected = if chosen { "kit-combo-highlight" } else { "" };
        let focus = if chosen && active && key == "quick" {
            "focus-on-update"
        } else {
            ""
        };
        let (label, content, size) = match key {
            "stock" => (STOCKS[i].0, quote(&id, i), "command-quote"),
            "variable" => (
                entries(key)[i].label,
                custom(&id, i),
                if i == 0 {
                    "command-compact"
                } else {
                    "command-expanded"
                },
            ),
            _ => (
                entries(key)[i].label,
                standard(&id, key, i),
                "command-standard",
            ),
        };
        let class = format!(
            "command-row center-face selected-face {size} {selected} {focus} {}",
            self.keys(key)
        );
        button::<SERVER>(&id, label, &class)
            .with_selected(chosen)
            .render_with_content(content, enabled)
    }
}

fn custom(id: &str, i: usize) -> Html {
    let label = text(
        &format!("{id}-label"),
        entries("variable")[i].label,
        "kit-combo-label",
    );
    let detail = (i == 1).then(|| {
        text(
            &format!("{id}-detail"),
            "Its extra detail gives this row a different height.",
            "command-muted",
        )
    });
    foundation_ui_runtime::html! {<Stack class="kit-combo-section" spacing="4">{label}{detail}</Stack>}
}

fn standard(id: &str, key: &str, i: usize) -> Html {
    let entry = &entries(key)[i];
    let label = text(
        &format!("{id}-label"),
        entry.label,
        if disabled(key, i) {
            "kit-combo-label kit-combo-muted"
        } else {
            "kit-combo-label"
        },
    );
    let glyph = icon(&format!("{id}-icon"), entry.icon, 16);
    let end = if matches!(key, "inline" | "dialog") && i == 1 {
        Some(icon(&format!("{id}-check"), "check", 14))
    } else if entry.key.is_empty() {
        None
    } else {
        let hint = match (cfg!(target_os = "macos"), entry.key) {
            (true, "backspace") => "⌫".to_owned(),
            (false, "backspace") => "Backspace".to_owned(),
            (true, key) => format!("⌘{}", key.to_uppercase()),
            (false, key) => format!("Ctrl+{}", key.to_uppercase()),
        };
        Some(text(
            &format!("{id}-hint"),
            &hint,
            "command-muted command-key",
        ))
    };
    foundation_ui_runtime::html! {<Stack axis="horizontal" spacing="8" align="center" class="kit-combo-face">{glyph}{label}<Stack class="kit-combo-fill"/>{end}</Stack>}
}

fn quote(id: &str, i: usize) -> Html {
    let (symbol, company, price, change) = STOCKS[i];
    let code = text(&format!("{id}-symbol"), symbol, "kit-combo-label");
    let company = text(&format!("{id}-company"), company, "command-muted");
    let price = text(&format!("{id}-price"), price, "kit-combo-label");
    let tone = if change.starts_with('-') {
        "command-loss"
    } else {
        "command-gain"
    };
    let delta = text(&format!("{id}-change"), change, tone);
    foundation_ui_runtime::html! {
        <Stack axis="horizontal" class="kit-combo-face" align="center" spacing="12">
            <Stack class="kit-combo-fill" spacing="2">{code}{company}</Stack>
            <Stack align="end" spacing="2">{price}{delta}</Stack>
        </Stack>
    }
}
