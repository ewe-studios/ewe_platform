use super::{
    dsl::LanguageSteps,
    protocol::{Action, Focus, Input, Language, LanguageDriver, Story, Text},
};

use Action::{
    OpenFileMenu, OpenStory, RefreshFiles, ReturnToCatalog, SelectLanguage, TabFromCatalogControl,
};
use Input::{Pointer, PreserveKeyboardFocus};
use Language::{English, French, Japanese};

pub(super) const FILE: &str = "File";
pub(super) const DRAFT_FILE: &str = "File {draft}";
pub(super) const FRENCH_FILE: &str = "Fichier";
pub(super) const FRENCH_MENU_ONCE: &str = "Ouvertures du menu Fichier : 1";
pub(super) const FRENCH_CATALOG: &str = "Explorateur de composants";

const FRENCH_FOCUSED_CARD: &str = "Utiliser la commande qui a le focus";

async fn given_the_file_command_has_keyboard_focus<D: LanguageDriver>(
    driver: &D,
) -> LanguageSteps<'_, D> {
    let steps = LanguageSteps::new(driver);
    steps.then_the_file_command_reads(FILE).await;
    driver.act(TabFromCatalogControl);
    steps.then_focus_is(&Focus::FileCommand);
    steps
}

async fn given_i_refreshed_files_while_the_command_has_focus<D: LanguageDriver>(
    driver: &D,
) -> LanguageSteps<'_, D> {
    let steps = given_the_file_command_has_keyboard_focus(driver).await;
    driver.act(RefreshFiles(PreserveKeyboardFocus));
    steps.then_i_read(Text::NextFile, "Archive").await;
    steps.then_focus_is(&Focus::FileCommand);
    steps
}

async fn given_i_have_a_focused_french_file_command<D: LanguageDriver>(
    driver: &D,
) -> LanguageSteps<'_, D> {
    let steps = given_i_refreshed_files_while_the_command_has_focus(driver).await;
    driver.act(SelectLanguage(French, PreserveKeyboardFocus));
    steps.then_the_file_command_reads(FRENCH_FILE).await;
    steps.then_focus_is(&Focus::FileCommand);
    steps
}

async fn given_i_opened_the_french_file_menu<D: LanguageDriver>(
    driver: &D,
) -> LanguageSteps<'_, D> {
    let steps = given_i_have_a_focused_french_file_command(driver).await;
    driver.act(OpenFileMenu);
    steps.then_i_read(Text::MenuCount, FRENCH_MENU_ONCE).await;
    steps.then_focus_is(&Focus::FileCommand);
    steps
}

async fn given_i_returned_to_the_french_catalog<D: LanguageDriver>(
    driver: &D,
) -> LanguageSteps<'_, D> {
    let steps = given_i_opened_the_french_file_menu(driver).await;
    driver.act(ReturnToCatalog(PreserveKeyboardFocus));
    steps.then_i_read(Text::CatalogTitle, FRENCH_CATALOG).await;
    steps
}

async fn given_i_reopened_the_french_story<D: LanguageDriver>(driver: &D) -> LanguageSteps<'_, D> {
    let steps = given_i_returned_to_the_french_catalog(driver).await;
    driver.act(OpenStory(Story::FocusedCommand));
    steps.then_the_file_command_reads(FRENCH_FILE).await;
    steps.then_i_read(Text::NextFile, "Archive").await;
    steps
}

async fn given_i_refreshed_the_reopened_french_story<D: LanguageDriver>(
    driver: &D,
) -> LanguageSteps<'_, D> {
    let steps = given_i_reopened_the_french_story(driver).await;
    driver.act(RefreshFiles(Pointer));
    steps.then_i_read(Text::NextFile, "Notes").await;
    steps
}

async fn given_i_use_the_french_fallback_command<D: LanguageDriver>(
    driver: &D,
) -> LanguageSteps<'_, D> {
    let steps = LanguageSteps::new(driver);
    driver.act(SelectLanguage(French, Pointer));
    steps.then_the_file_command_reads(FILE).await;
    steps
}

async fn given_i_updated_the_file_list<D: LanguageDriver>(driver: &D) -> LanguageSteps<'_, D> {
    let steps = LanguageSteps::new(driver);
    driver.act(RefreshFiles(Pointer));
    steps.then_i_read(Text::NextFile, "Archive").await;
    steps
}

pub(super) async fn keeps_keyboard_focus_when_the_file_list_updates(driver: &impl LanguageDriver) {
    let steps = given_the_file_command_has_keyboard_focus(driver).await;

    steps.when_i(RefreshFiles(PreserveKeyboardFocus));

    steps.then_i_read(Text::NextFile, "Archive").await;
    steps.then_focus_is(&Focus::FileCommand);
}

pub(super) async fn keeps_the_focused_command_through_language_and_list_changes(
    driver: &impl LanguageDriver,
) {
    let steps = given_i_refreshed_files_while_the_command_has_focus(driver).await;

    steps.when_i(SelectLanguage(French, PreserveKeyboardFocus));

    steps.then_the_file_command_reads(FRENCH_FILE).await;
    steps.then_focus_is(&Focus::FileCommand);
    steps.then_i_read(Text::LanguageNavigation, "Langue").await;
    steps.then_i_read(Text::FilesHeading, "Fichiers").await;
    steps
        .then_i_read(Text::LanguageOptions, "Langues disponibles")
        .await;
    steps
        .then_i_read(Text::RefreshList, "Actualiser la liste des fichiers")
        .await;
    steps.then_i_read(Text::PhotoCounter, "Photo 2 sur 5").await;
}

pub(super) async fn opens_the_translated_file_menu_once(driver: &impl LanguageDriver) {
    let steps = given_i_have_a_focused_french_file_command(driver).await;

    steps.when_i(OpenFileMenu);

    steps.then_i_read(Text::MenuCount, FRENCH_MENU_ONCE).await;
    steps.then_i_read(Text::PrivateFileName, FILE).await;
    driver.capture_story(Story::FocusedCommand);
    steps.then_focus_is(&Focus::FileCommand);
}

pub(super) async fn clears_the_discarded_command_focus_when_returning_to_the_catalog(
    driver: &impl LanguageDriver,
) {
    let steps = given_i_opened_the_french_file_menu(driver).await;

    steps.when_i(ReturnToCatalog(PreserveKeyboardFocus));

    steps.then_i_read(Text::CatalogTitle, FRENCH_CATALOG).await;
    steps
        .then_i_read(Text::StoryTitle(Story::FocusedCommand), FRENCH_FOCUSED_CARD)
        .await;
    steps.then_the_file_command_is_absent();
    steps.then_focus_is(&Focus::Unnamed);
}

pub(super) async fn restores_the_translated_command_and_list_when_reopening_the_story(
    driver: &impl LanguageDriver,
) {
    let steps = given_i_returned_to_the_french_catalog(driver).await;

    steps.when_i(OpenStory(Story::FocusedCommand));

    steps.then_the_file_command_reads(FRENCH_FILE).await;
    steps.then_i_read(Text::NextFile, "Archive").await;
}

pub(super) async fn refreshes_the_list_after_reopening_the_story(driver: &impl LanguageDriver) {
    let steps = given_i_reopened_the_french_story(driver).await;

    steps.when_i(RefreshFiles(Pointer));

    steps.then_i_read(Text::NextFile, "Notes").await;
}

pub(super) async fn reads_the_english_command_after_returning_to_english(
    driver: &impl LanguageDriver,
) {
    let steps = given_i_refreshed_the_reopened_french_story(driver).await;

    steps.when_i(SelectLanguage(English, Pointer));

    steps.then_the_file_command_reads(FILE).await;
    steps
        .then_i_read(Text::LanguageNavigation, "Language")
        .await;
    steps.then_i_read(Text::PhotoCounter, "Photo 2 of 5").await;
    steps.then_i_read(Text::PrivateFileName, FILE).await;
}

pub(super) async fn uses_the_original_command_when_a_translation_is_missing(
    driver: &impl LanguageDriver,
) {
    let steps = LanguageSteps::new(driver);

    steps.when_i(SelectLanguage(French, Pointer));

    steps.then_i_read(Text::LanguageNavigation, "Langue").await;
    steps.then_the_file_command_reads(FILE).await;
}

pub(super) async fn opens_the_fallback_file_menu_once(driver: &impl LanguageDriver) {
    let steps = given_i_use_the_french_fallback_command(driver).await;

    steps.when_i(OpenFileMenu);

    steps.then_i_read(Text::MenuCount, FRENCH_MENU_ONCE).await;
    steps.then_i_read(Text::PrivateFileName, FILE).await;
    driver.capture_story(Story::MissingCommand);
}

pub(super) async fn keeps_the_translated_command_when_the_list_updates(
    driver: &impl LanguageDriver,
) {
    let steps = LanguageSteps::new(driver);
    steps.then_the_file_command_reads(FRENCH_FILE).await;

    steps.when_i(RefreshFiles(Pointer));

    steps.then_i_read(Text::NextFile, "Archive").await;
    steps.then_the_file_command_reads(FRENCH_FILE).await;
    steps.then_i_read(Text::PrivateFileName, FILE).await;
    driver.capture_story(Story::UpdatedList);
}

pub(super) async fn keeps_a_list_update_when_the_language_changes(driver: &impl LanguageDriver) {
    let steps = given_i_updated_the_file_list(driver).await;

    steps.when_i(SelectLanguage(French, Pointer));
    steps.then_the_file_command_reads(FRENCH_FILE).await;
    steps.then_i_read(Text::PrivateFileName, FILE).await;
    driver.capture_story(Story::ConcurrentList);
}

pub(super) async fn reads_the_japanese_counter_in_its_natural_order(driver: &impl LanguageDriver) {
    let steps = LanguageSteps::new(driver);
    steps.when_i(SelectLanguage(Japanese, Pointer));
    steps.then_i_read(Text::PhotoCounter, "5枚中2枚目").await;
    steps
        .then_i_read(Text::SelectedPhoto, "選択中の写真：2枚目")
        .await;
    steps.then_i_read(Text::PrivateFileName, FILE).await;
    driver.capture_story(Story::PhotoOrder);
}

pub(super) async fn keeps_every_character_in_a_personal_file_name(driver: &impl LanguageDriver) {
    let steps = LanguageSteps::new(driver);
    steps.when_i(SelectLanguage(French, Pointer));
    steps.then_the_file_command_reads(FRENCH_FILE).await;
    steps.then_i_read(Text::PrivateFileName, DRAFT_FILE).await;
    driver.capture_story(Story::PrivateName);
}

pub(super) async fn uses_the_original_counter_when_a_translation_is_missing(
    driver: &impl LanguageDriver,
) {
    let steps = LanguageSteps::new(driver);
    steps.when_i(SelectLanguage(French, Pointer));
    steps.then_the_file_command_reads(FRENCH_FILE).await;
    steps.then_i_read(Text::PhotoCounter, "Photo 2 of 5").await;
    steps.then_i_read(Text::PrivateFileName, FILE).await;
    driver.capture_story(Story::MissingCounter);
}
