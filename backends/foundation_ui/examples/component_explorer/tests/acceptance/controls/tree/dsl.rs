use super::protocol::{Input, Item, TreePanel};

#[derive(Debug)]
pub(super) enum Observation {
    Visible(Item, bool),
    Selected(Item, bool),
    Expanded(Item, bool),
    Focused(Item),
    Text(Item, &'static str),
    Value(Item, &'static str),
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

    pub(super) async fn given_the_command_count(&mut self, count: usize) {
        self.given_observations(&[Observation::CommandCount(count)])
            .await;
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
                CommandCount(count) => {
                    assert_eq!(
                        self.0.text(Item::Count).await,
                        Some(format!("Commands: {count}"))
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
        assert!(instructions.contains("Enter") && instructions.contains("Right-click"));
    }

    pub(super) async fn then_the_path_matches_a_selected_root(&mut self) {
        match self.0.text(Item::Path).await.as_deref() {
            Some("Documents") => {
                self.then(&[Observation::Selected(Item::Folder, true)])
                    .await;
            }
            Some("Notes.txt") => self.then(&[Observation::Selected(Item::Notes, true)]).await,
            path => panic!("Select Item must choose a loaded root, got {path:?}"),
        }
    }

    async fn apply(&mut self, input: Input) {
        assert!(self.0.act(input).await, "Apply {input:?}");
    }
}
