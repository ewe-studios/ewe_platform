//! Verify the browser state across language changes, navigation, and document sessions.

use super::{
    dsl::LanguageSteps,
    protocol::{Action, Focus, Input, Language, LanguageDriver, Story, Surface, Text},
    spec::{DRAFT_FILE, FILE, FRENCH_CATALOG, FRENCH_FILE, FRENCH_MENU_ONCE},
    translations::TRANSLATIONS,
};

use Action::{OpenFileMenu, OpenStory, RefreshFiles, ReturnToCatalog, SelectLanguage, ShowStories};
use Input::{Pointer, PreserveKeyboardFocus};
use Language::{Arabic, English, French, Japanese};

const JAPANESE_CATALOG: &str = "コンポーネントエクスプローラー";
const JAPANESE_FILE: &str = "ファイル";

pub(super) async fn translates_the_story_and_catalog_while_keeping_application_state(
    driver: &impl LanguageDriver,
) {
    let steps = LanguageSteps::new(driver);
    let mut menu_opened = "File menu opens: 1";
    for translation in TRANSLATIONS {
        driver.act(OpenFileMenu);
        steps.then_i_read(Text::MenuCount, menu_opened).await;
        steps.then_focus_is(&Focus::FileCommand);

        driver.act(SelectLanguage(translation.language, PreserveKeyboardFocus));
        for (target, expected) in translation.story_text() {
            steps.then_i_read(target, expected).await;
        }
        steps.then_the_file_command_reads(translation.command).await;
        steps.then_the_layout_uses(Surface::Story, translation.language);
        steps.then_focus_is(&Focus::FileCommand);
        for (language, endonym) in [
            (English, "English"),
            (French, "Français"),
            (Japanese, "日本語"),
            (Arabic, "العربية"),
        ] {
            steps
                .then_i_read(Text::LanguageOption(language), endonym)
                .await;
        }
        steps.then_i_read(Text::PrivateFileName, FILE).await;
        steps.then_i_read(Text::NextFile, "Notes").await;
        driver.act(RefreshFiles(Pointer));
        steps.then_i_read(Text::NextFile, "Archive").await;
        steps.then_the_file_command_reads(translation.command).await;

        driver.act(ReturnToCatalog(Pointer));
        steps
            .then_i_read(Text::CatalogTitle, translation.catalog_title)
            .await;
        steps.then_the_layout_uses(Surface::Catalog, translation.language);
        driver.act(ShowStories);
        steps
            .then_i_read(Text::CommandGroup, translation.command_group)
            .await;
        steps
            .then_i_read(Text::CatalogGroup, translation.catalog_group)
            .await;
        for &(story, expected) in &translation.titles {
            steps.then_i_read(Text::StoryTitle(story), expected).await;
        }

        driver.act(OpenStory(Story::UpdatedList));
        steps
            .then_i_read(Text::StoryHeading, translation.updated_heading)
            .await;
        steps.then_the_layout_uses(Surface::Story, translation.language);
        steps.then_the_file_command_reads(translation.command).await;
        driver.act(ReturnToCatalog(Pointer));
        steps
            .then_i_read(Text::CatalogTitle, translation.catalog_title)
            .await;

        driver.act(OpenStory(Story::PrivateName));
        steps
            .then_i_read(Text::StoryHeading, translation.private_heading)
            .await;
        steps.then_i_read(Text::PrivateFileName, DRAFT_FILE).await;
        driver.act(ReturnToCatalog(Pointer));
        steps
            .then_i_read(Text::CatalogTitle, translation.catalog_title)
            .await;

        driver.act(OpenStory(Story::FocusedCommand));
        steps
            .then_i_read(Text::StoryHeading, translation.story_heading)
            .await;
        menu_opened = translation.menu_count;
    }
}

pub(super) async fn begin_the_first_document(first_driver: &impl LanguageDriver) {
    let first = LanguageSteps::new(first_driver);
    first_driver.act(SelectLanguage(French, Pointer));
    first.then_the_file_command_reads(FRENCH_FILE).await;
    first_driver.act(OpenFileMenu);
    first.then_i_read(Text::MenuCount, FRENCH_MENU_ONCE).await;
    first_driver.act(RefreshFiles(Pointer));
    first.then_i_read(Text::NextFile, "Archive").await;
}

pub(super) async fn begin_the_second_document(second_driver: &impl LanguageDriver) {
    let second = LanguageSteps::new(second_driver);
    second_driver.act(SelectLanguage(Japanese, Pointer));
    second.then_the_file_command_reads(JAPANESE_FILE).await;
    second.then_i_read(Text::PrivateFileName, DRAFT_FILE).await;
    second.then_i_read(Text::NextFile, "Notes").await;
}

pub(super) async fn the_first_document_keeps_its_own_language_and_file_list(
    first_driver: &impl LanguageDriver,
) {
    let first = LanguageSteps::new(first_driver);
    first_driver.act(ReturnToCatalog(Pointer));
    first.then_i_read(Text::CatalogTitle, FRENCH_CATALOG).await;
    first_driver.act(OpenStory(Story::FocusedCommand));
    first.then_the_file_command_reads(FRENCH_FILE).await;
    first.then_i_read(Text::NextFile, "Archive").await;
    first.then_i_read(Text::PrivateFileName, FILE).await;
    first.then_i_read(Text::MenuCount, FRENCH_MENU_ONCE).await;
    first_driver.act(RefreshFiles(Pointer));
    first.then_i_read(Text::NextFile, "Notes").await;
}

pub(super) async fn the_second_document_updates_its_own_file_list(
    second_driver: &impl LanguageDriver,
) {
    let second = LanguageSteps::new(second_driver);
    second_driver.act(ReturnToCatalog(Pointer));
    second
        .then_i_read(Text::CatalogTitle, JAPANESE_CATALOG)
        .await;
    second_driver.act(OpenStory(Story::PrivateName));
    second.then_the_file_command_reads(JAPANESE_FILE).await;
    second_driver.act(RefreshFiles(Pointer));
    second.then_i_read(Text::NextFile, "Archive").await;
    second.then_i_read(Text::PrivateFileName, DRAFT_FILE).await;
}

pub(super) async fn the_first_document_stays_unchanged(first_driver: &impl LanguageDriver) {
    let first = LanguageSteps::new(first_driver);
    first.then_the_file_command_reads(FRENCH_FILE).await;
    first.then_i_read(Text::NextFile, "Notes").await;
}
