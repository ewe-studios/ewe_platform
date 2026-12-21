use super::protocol::{Action, Direction, Focus, Language, LanguageDriver, Side, Surface, Text};

pub(super) struct LanguageSteps<'a, D> {
    driver: &'a D,
}

impl<'a, D: LanguageDriver> LanguageSteps<'a, D> {
    pub(super) fn new(driver: &'a D) -> Self {
        Self { driver }
    }

    pub(super) fn when_i(&self, action: Action) {
        self.driver.act(action);
    }

    pub(super) async fn then_i_read(&self, target: Text, expected: &str) {
        assert_eq!(
            self.driver.text(target, expected).await,
            expected,
            "{target:?}"
        );
    }

    pub(super) async fn then_the_file_command_reads(&self, expected: &str) {
        self.then_i_read(Text::FileCommand, expected).await;
        assert_eq!(
            self.driver.command_accessible_name().as_deref(),
            Some(expected),
            "File command accessible name"
        );
    }

    pub(super) fn then_focus_is(&self, expected: &Focus) {
        assert_eq!(&self.driver.focused_control(), expected, "Keyboard focus");
    }

    pub(super) fn then_the_file_command_is_absent(&self) {
        assert!(
            !self.driver.command_exists(),
            "The catalog removes the File command"
        );
    }

    pub(super) fn then_the_layout_uses(&self, surface: Surface, language: Language) {
        let layout = self.driver.layout(surface);
        let (direction, side) = match language {
            Language::Arabic => (Direction::RightToLeft, Side::Right),
            _ => (Direction::LeftToRight, Side::Left),
        };

        assert_eq!(
            layout.language.as_deref(),
            Some(language.tag()),
            "{surface:?} language"
        );
        assert_eq!(
            layout.root_direction.as_ref(),
            Some(&direction),
            "{surface:?} direction"
        );
        assert_eq!(
            layout.child_direction,
            Some(direction),
            "{surface:?} child direction"
        );
        if let Surface::Story = surface {
            assert_eq!(layout.command_side, Some(side), "File command side");
        }
    }
}
