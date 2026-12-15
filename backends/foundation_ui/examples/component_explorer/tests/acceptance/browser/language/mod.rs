//! Register each language story with a fresh Chromium fixture per delivery mode.

mod driver;
mod dsl;
mod protocol;
#[path = "../../../integration/browser_language_session.rs"]
mod session;
mod spec;
mod translations;

use component_explorer::language::CASES;
use foundation_core::valtron::block_on_future_scoped;

use self::{
    driver::{BrowserLanguage, Delivery, story_name},
    dsl::LanguageSteps,
    protocol::{Story, Text},
};
use super::{assert_focused, click, local_app, read, run_browser, wait_until_ready};

macro_rules! register_story {
    ($delivery:ident, $story:ident, $scenario:ident) => {
        #[test]
        #[ignore = "Requires Chromium and the Component Explorer web build in Local mode"]
        fn $scenario() {
            let delivery = Delivery::$delivery;
            let story = Story::$story;
            let ctx = foundation_core::env::host();
            let app = match delivery {
                Delivery::Local => local_app(ctx.clone()),
                Delivery::Server => component_explorer::server::app(ctx.clone()).unwrap(),
            };
            run_browser(app, ctx, |_, page, address| {
                let driver = BrowserLanguage::open(page, address, delivery, story);
                block_on_future_scoped(async {
                    if let Delivery::Local = delivery {
                        let expected = match story {
                            Story::UpdatedList => "Langue",
                            _ => "Language",
                        };
                        LanguageSteps::new(&driver)
                            .then_i_read(Text::LanguageNavigation, expected)
                            .await;
                    }
                    spec::$scenario(&driver).await;
                });
            });
        }
    };
}

macro_rules! register_language_cases {
    ($($story:ident => $scenario:ident),+; $($extra_story:ident => $extra:ident),+ $(,)?) => {
        mod local {
            use super::*;

            $(register_story!(Local, $story, $scenario);)+
            $(register_story!(Local, $extra_story, $extra);)+

            #[test]
            #[ignore = "Requires Chromium and the Component Explorer web build"]
            fn translates_the_story_and_catalog_while_keeping_application_state() {
                let ctx = foundation_core::env::host();
                let app = local_app(ctx.clone());
                run_browser(app, ctx, |_, page, address| {
                    let driver =
                        BrowserLanguage::open(page, address, Delivery::Local, Story::FocusedCommand);
                    block_on_future_scoped(async {
                        LanguageSteps::new(&driver)
                            .then_i_read(Text::LanguageNavigation, "Language")
                            .await;
                        session::translates_the_story_and_catalog_while_keeping_application_state(&driver)
                            .await;
                    });
                });
            }
        }

        mod server {
            use super::*;

            $(register_story!(Server, $story, $scenario);)+
            $(register_story!(Server, $extra_story, $extra);)+

            #[test]
            #[ignore = "Requires an installed Chromium browser"]
            fn translates_the_story_and_catalog_while_keeping_application_state() {
                let ctx = foundation_core::env::host();
                let app = component_explorer::server::app(ctx.clone()).unwrap();
                run_browser(app, ctx, |_, page, address| {
                    let driver =
                        BrowserLanguage::open(page, address, Delivery::Server, Story::FocusedCommand);
                    block_on_future_scoped(
                        session::translates_the_story_and_catalog_while_keeping_application_state(&driver),
                    );
                });
            }

            #[test]
            #[ignore = "Requires an installed Chromium browser"]
            fn removes_focus_when_the_command_becomes_disabled() {
                let ctx = foundation_core::env::host();
                let mut app = component_explorer::server::app(ctx.clone()).unwrap();
                super::super::super::focus_fixture::mount(&mut app);
                run_browser(app, ctx, |_, page, address| {
                    page.goto(&format!("{address}/focus-contract")).unwrap();
                    wait_until_ready(page);
                    click(page, "test-command");
                    assert_focused(page, "test-command");
                    page.eval("document.getElementById('disable-command').click()")
                        .unwrap();
                    read(page, "test-command", "Disabled command");
                    assert_eq!(
                        page.eval("document.getElementById('test-command').disabled")
                            .unwrap(),
                        true
                    );
                    assert_focused(page, "");
                });
            }

            #[test]
            #[ignore = "Requires an installed Chromium browser"]
            fn keeps_each_document_language_menu_and_files_independent() {
                let ctx = foundation_core::env::host();
                let app = component_explorer::server::app(ctx.clone()).unwrap();
                run_browser(app, ctx, |browser, first, address| {
                    let first_driver =
                        BrowserLanguage::open(first, address, Delivery::Server, Story::FocusedCommand);
                    block_on_future_scoped(session::begin_the_first_document(&first_driver));

                    let second = browser.new_page().unwrap();
                    let second_driver =
                        BrowserLanguage::open(&second, address, Delivery::Server, Story::PrivateName);
                    second.activate().unwrap();
                    block_on_future_scoped(session::begin_the_second_document(&second_driver));

                    first.activate().unwrap();
                    block_on_future_scoped(
                        session::the_first_document_keeps_its_own_language_and_file_list(&first_driver),
                    );
                    second.activate().unwrap();
                    block_on_future_scoped(session::the_second_document_updates_its_own_file_list(
                        &second_driver,
                    ));
                    block_on_future_scoped(session::the_first_document_stays_unchanged(&first_driver));
                });
            }
        }

        #[test]
        fn registrations_match_the_explorer_language_cases() {
            let registered = [$(Story::$story),+];
            let expected: Vec<_> = CASES.iter().map(|case| case.name).collect();
            assert_eq!(registered.map(story_name).as_slice(), expected, "Registered cases");

            for translation in translations::TRANSLATIONS {
                assert_eq!(
                    translation.titles.map(|(story, _)| story),
                    registered,
                    "Translation cases for {}",
                    translation.language.tag()
                );
            }
        }
    };
}

register_language_cases!(
    FocusedCommand => keeps_the_focused_command_through_language_and_list_changes,
    MissingCommand => uses_the_original_command_when_a_translation_is_missing,
    UpdatedList => keeps_the_translated_command_when_the_list_updates,
    ConcurrentList => keeps_a_list_update_when_the_language_changes,
    PhotoOrder => reads_the_japanese_counter_in_its_natural_order,
    PrivateName => keeps_every_character_in_a_personal_file_name,
    MissingCounter => uses_the_original_counter_when_a_translation_is_missing;
    FocusedCommand => keeps_keyboard_focus_when_the_file_list_updates,
    FocusedCommand => opens_the_translated_file_menu_once,
    FocusedCommand => clears_the_discarded_command_focus_when_returning_to_the_catalog,
    FocusedCommand => restores_the_translated_command_and_list_when_reopening_the_story,
    FocusedCommand => refreshes_the_list_after_reopening_the_story,
    FocusedCommand => reads_the_english_command_after_returning_to_english,
    MissingCommand => opens_the_fallback_file_menu_once,
);
