use std::path::Path;

use foundation_browser::{BrowserError, Page};

use super::super::{click, open_stories, open_story, wait_until_ready, POLL, TIMEOUT};
use super::protocol::{
    Action, Direction, Focus, Input, Language, LanguageDriver, Layout, Side, Story, Surface, Text,
};

#[derive(Clone, Copy)]
pub(super) enum Delivery {
    Local,
    Server,
}

impl Delivery {
    const fn capture_prefix(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Server => "server",
        }
    }
}

pub(super) const fn story_name(story: Story) -> &'static str {
    match story {
        Story::FocusedCommand => "focused-command",
        Story::MissingCommand => "missing-command",
        Story::UpdatedList => "updated-list",
        Story::ConcurrentList => "concurrent-list",
        Story::PhotoOrder => "photo-order",
        Story::PrivateName => "private-name",
        Story::MissingCounter => "missing-counter",
    }
}

fn language_control(language: Language) -> String {
    format!("language-{}", language.tag())
}

fn text_target(target: Text) -> String {
    match target {
        Text::LanguageNavigation => "language-navigation",
        Text::CatalogControl => "show-catalog",
        Text::FilesHeading => "files-heading",
        Text::FileCommand => "file-command",
        Text::MenuCount => "file-menu-count",
        Text::PhotoCounter => "photo-counter",
        Text::SelectedPhoto => "selected-photo",
        Text::RefreshList => "refresh-file-list",
        Text::LanguageOptions => "language-options",
        Text::StoryHeading => "language-heading",
        Text::LanguageOption(language) => return language_control(language),
        Text::PrivateFileName => "private-file-name",
        Text::NextFile => "next-file",
        Text::CatalogTitle => "catalog-title",
        Text::CommandGroup => "command-group",
        Text::CatalogGroup => "catalog-group",
        Text::StoryTitle(story) => story_name(story),
    }
    .into()
}

fn direction(observed: Option<&str>) -> Option<Direction> {
    match observed {
        Some("ltr") => Some(Direction::LeftToRight),
        Some("rtl") => Some(Direction::RightToLeft),
        _ => None,
    }
}

pub(super) struct BrowserLanguage<'a, 'b> {
    page: &'a Page<'b>,
    delivery: Delivery,
}

impl<'a, 'b> BrowserLanguage<'a, 'b> {
    pub(super) fn open(
        page: &'a Page<'b>,
        address: &str,
        delivery: Delivery,
        story: Story,
    ) -> Self {
        let name = story_name(story);
        match delivery {
            Delivery::Local => {
                page.goto(address).unwrap();
                wait_until_ready(page);
                open_story(page, name);
            }
            Delivery::Server => {
                page.goto(&format!("{address}/language/{name}")).unwrap();
                wait_until_ready(page);
            }
        }
        Self { page, delivery }
    }

    fn use_control(&self, name: &str, input: Input) {
        match input {
            Input::Pointer => click(self.page, name),
            Input::PreserveKeyboardFocus => {
                self.page
                    .eval(&format!("document.getElementById('{name}').click()"))
                    .unwrap();
            }
        }
    }
}

impl LanguageDriver for BrowserLanguage<'_, '_> {
    fn act(&self, action: Action) {
        match action {
            Action::TabFromCatalogControl => {
                self.page.locator("#show-catalog").press("Tab").unwrap();
            }
            Action::RefreshFiles(input) => self.use_control("refresh-file-list", input),
            Action::SelectLanguage(language, input) => {
                self.use_control(&language_control(language), input);
            }
            Action::OpenFileMenu => click(self.page, "file-command"),
            Action::ReturnToCatalog(input) => self.use_control("show-catalog", input),
            Action::ShowStories => open_stories(self.page),
            Action::OpenStory(story) => open_story(self.page, story_name(story)),
        }
    }

    async fn text(&self, target: Text, wait_for: &str) -> String {
        let selector = format!("#{}", text_target(target));
        let locator = self.page.locator(&selector);
        match self
            .page
            .wait_for_observation(wait_for, TIMEOUT, POLL, || {
                locator
                    .text()
                    .map(|actual| (actual == wait_for).then_some(actual))
            })
            .await
        {
            Ok(actual) => actual,
            Err(BrowserError::Timeout { .. }) => locator.text().expect("Read the browser text"),
            Err(error) => panic!("Read {selector}: {error}"),
        }
    }

    fn command_accessible_name(&self) -> Option<String> {
        self.page
            .locator("button#file-command")
            .attribute("aria-label")
            .unwrap()
    }

    fn command_exists(&self) -> bool {
        self.page
            .eval("document.getElementById('file-command') !== null")
            .unwrap()
            .as_bool()
            .unwrap()
    }

    fn focused_control(&self) -> Focus {
        let focus = self.page.eval("document.activeElement.id").unwrap();
        match focus.as_str().expect("Read the focused element name") {
            "file-command" => Focus::FileCommand,
            "" => Focus::Unnamed,
            name => Focus::Other(name.into()),
        }
    }

    fn layout(&self, surface: Surface) -> Layout {
        let (selector, child) = match surface {
            Surface::Story => ("#language-case", "file-command"),
            Surface::Catalog => ("#component-catalog", "catalog-title"),
        };
        let root = self.page.locator(selector);
        let child_direction = self
            .page
            .eval(&format!(
                "getComputedStyle(document.getElementById('{child}')).direction"
            ))
            .unwrap();
        let command_side = match surface {
            Surface::Story => {
                let on_right = self.page.eval("(() => { const body = document.getElementById('language-content').getBoundingClientRect(); const button = document.getElementById('file-command').getBoundingClientRect(); return button.left + button.width / 2 > body.left + body.width / 2; })()").unwrap();
                on_right
                    .as_bool()
                    .map(|is_right| if is_right { Side::Right } else { Side::Left })
            }
            Surface::Catalog => None,
        };
        Layout {
            language: root.attribute("lang").unwrap(),
            root_direction: direction(root.attribute("dir").unwrap().as_deref()),
            child_direction: direction(child_direction.as_str()),
            command_side,
        }
    }

    fn capture_story(&self, story: Story) {
        if let Some(directory) = std::env::var_os("EWE_LANGUAGE_CAPTURES") {
            let mode = self.delivery.capture_prefix();
            let name = story_name(story);
            self.page
                .screenshot(Path::new(&directory).join(format!("{mode}-{name}.png")))
                .unwrap();
        }
    }
}
