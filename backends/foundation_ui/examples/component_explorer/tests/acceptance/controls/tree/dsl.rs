use super::protocol::{IconKind, Input, Item, TreePanel};

#[derive(Debug)]
pub(super) enum Observation {
    Visible(Item, bool),
    Selected(Item, bool),
    Expanded(Item, bool),
    Focused(Item),
    Text(Item, &'static str),
    Value(Item, &'static str),
    Icon(Item, IconKind),
    Above(Item, Item),
    IndentDelta(Item, Item, f32),
    Clipboard(&'static str),
    Log(&'static str),
    CommandCount(usize),
}

pub(super) struct FileTree<'a, D>(&'a mut D);

impl<'a, D: TreePanel> FileTree<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self(panel)
    }

    pub(super) async fn given(&mut self, setup: &[Input]) {
        for &input in setup {
            self.apply(input).await;
        }
    }

    pub(super) async fn when(&mut self, input: Input) {
        self.apply(input).await;
    }

    pub(super) async fn given_observations(&mut self, expectations: &[Observation]) {
        self.then(expectations).await;
    }

    pub(super) async fn then(&mut self, expectations: &[Observation]) {
        for expected in expectations {
            use Observation::*;
            match *expected {
                Visible(item, visible) => {
                    assert_eq!(self.0.visible(item).await, visible, "{expected:?}");
                }
                Selected(item, selected) => {
                    assert_eq!(self.0.selected(item).await, Some(selected), "{expected:?}");
                }
                Expanded(item, expanded) => {
                    assert_eq!(self.0.expanded(item).await, Some(expanded), "{expected:?}");
                }
                Focused(item) => assert!(self.0.focused(item).await, "{expected:?}"),
                Text(item, text) => {
                    assert_eq!(
                        self.0.text(item).await.as_deref(),
                        Some(text),
                        "{expected:?}"
                    );
                }
                Value(item, text) => {
                    assert_eq!(
                        self.0.value(item).await.as_deref(),
                        Some(text),
                        "{expected:?}"
                    );
                }
                Icon(item, kind) => {
                    assert_eq!(self.0.icon(item).await, Some(kind), "{expected:?}");
                }
                Above(upper, lower) => {
                    assert!(self.0.above(upper, lower).await, "{expected:?}");
                }
                IndentDelta(child, parent, expected_px) => {
                    let delta = self
                        .0
                        .indent_delta(child, parent)
                        .await
                        .unwrap_or_else(|| panic!("Measure indent for {expected:?}"));
                    assert!(
                        (delta - expected_px).abs() < 0.5,
                        "{expected:?}: got {delta}"
                    );
                }
                Clipboard(text) => {
                    assert_eq!(
                        self.0.clipboard_text().await.as_deref(),
                        Some(text),
                        "{expected:?}"
                    );
                }
                Log(line) => {
                    assert_eq!(
                        self.0.hidden_text(Item::Result).await.as_deref(),
                        Some(line),
                        "{expected:?}"
                    );
                    assert!(
                        !self.0.visible(Item::Result).await,
                        "Diagnostic log must stay hidden"
                    );
                }
                CommandCount(count) => {
                    assert_eq!(
                        self.0.hidden_text(Item::Count).await,
                        Some(format!("Commands: {count}")),
                        "{expected:?}"
                    );
                }
            }
        }
    }

    pub(super) async fn then_the_instructions_describe_enter_and_right_click(&mut self) {
        let instructions = self
            .0
            .text(Item::Instructions)
            .await
            .expect("Read File tree instructions");
        assert!(
            instructions.contains("enter") && instructions.contains("Right-click"),
            "Unexpected instructions: {instructions}"
        );
    }

    async fn apply(&mut self, input: Input) {
        assert!(self.0.act(input).await, "Apply {input:?}");
    }
}
