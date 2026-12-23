//! Define one trigger for each named sample outcome.

use super::{dsl::SampleCase, protocol::SampleRoutes};

pub(super) async fn act_and_observe<D: SampleRoutes>(mut sample: SampleCase<'_, D>) {
    sample.given_i_complete_the_previous_steps().await;
    sample.when_i_take_the_named_action().await;
    sample.then_i_see_the_expected_result();
}

macro_rules! sample_examples {
    ($register:ident) => {
        use $crate::sample_workflows::{
            dsl::Observation,
            protocol::{Action, Key, Media, Priority, Target, Viewport},
        };
        $register! {
            LABEL {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryLanguage), [],
                label_starts_with_the_original_value => Action::Enter(Target::Label), [
                    Observation::Text(Target::LabelValue, "AAA中文BB"),
                ],
                highlighting_label_keeps_the_text_accessible => Action::Enter(Target::LabelHighlight), [
                    Observation::AccessibleText("AAA中文BB", true),
                ],
                masking_label_hides_the_original_value => Action::Enter(Target::LabelMask), [
                    Observation::Text(Target::LabelValue, "•••••••"),
                    Observation::AccessibleText("AAA中文BB", false),
                ],
                resetting_label_restores_the_original_value => Action::Enter(Target::LabelReset), [
                    Observation::Text(Target::LabelValue, "AAA中文BB"),
                ],
                returning_from_label_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::Label),
                ],
            }
            LAYOUT_DIRECTION {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryLanguage), [],
                _ => Action::Enter(Target::LayoutDirection), [],
                _ => Action::Enter(Target::LayoutDirectionFlip), [],
                selecting_details_works_in_right_to_left_order => Action::Enter(Target::LayoutDirectionDetails), [
                    Observation::Selected(Target::LayoutDirectionDetails, true),
                ],
                saving_works_in_right_to_left_order => Action::Enter(Target::LayoutDirectionSave), [
                    Observation::Text(Target::LayoutDirectionResult, "Saved"),
                ],
                resetting_reading_direction_selects_overview => Action::Enter(Target::LayoutDirectionReset), [
                    Observation::Selected(Target::LayoutDirectionOverview, true),
                ],
                returning_from_layout_direction_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::LayoutDirection),
                ],
            }
            LIVE_REGION {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryLanguage), [],
                _ => Action::Enter(Target::LiveRegion), [],
                saving_reports_success => Action::Enter(Target::LiveRegionSave), [
                    Observation::Text(Target::LiveRegionSaveStatus, "Saved"),
                ],
                saving_again_keeps_the_success_message => Action::Enter(Target::LiveRegionSave), [
                    Observation::Text(Target::LiveRegionSaveStatus, "Saved"),
                ],
                a_save_error_has_urgent_priority_and_success_has_polite_priority => Action::Enter(Target::LiveRegionFail), [
                    Observation::Text(Target::LiveRegionErrorStatus, "Save failed"),
                    Observation::Priority(Target::LiveRegionSaveStatus, Priority::Polite),
                    Observation::Priority(Target::LiveRegionErrorStatus, Priority::Assertive),
                ],
                resetting_live_results_clears_both_messages => Action::Enter(Target::LiveRegionReset), [
                    Observation::DifferentText(Target::LiveRegionSaveStatus, "Saved"),
                    Observation::DifferentText(Target::LiveRegionErrorStatus, "Save failed"),
                ],
                returning_from_live_region_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::LiveRegion),
                ],
            }
            THEME_COLORS {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryLanguage), [],
                theme_colors_start_on_paper => Action::Enter(Target::ThemeColors), [
                    Observation::Text(Target::ThemeColorsCurrent, "Paper"),
                ],
                previewing_ink_leaves_paper_active => Action::Enter(Target::ThemeColorsPreview), [
                    Observation::Text(Target::ThemeColorsCurrent, "Paper"),
                    Observation::Text(Target::ThemeColorsCandidate, "Ink"),
                ],
                applying_ink_changes_the_active_theme => Action::Enter(Target::ThemeColorsApply), [
                    Observation::Text(Target::ThemeColorsCurrent, "Ink"),
                ],
                resetting_theme_restores_paper => Action::Enter(Target::ThemeColorsReset), [
                    Observation::Text(Target::ThemeColorsCurrent, "Paper"),
                ],
                returning_from_theme_colors_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::ThemeColors),
                ],
            }
            ACCORDION {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryNavigation), [],
                _ => Action::Enter(Target::Accordion), [],
                _ => Action::ReduceMotion, [],
                opening_accordion_content_keeps_account_open => Action::Enter(Target::AccordionContent), [
                    Observation::Shown(Target::AccordionAccessibleAnswer, false),
                    Observation::Shown(Target::AccordionContentAnswer, true),
                    Observation::Shown(Target::AccordionAccountAnswer, true),
                ],
                disabled_accordion_item_preserves_both_answers => Action::Reject(Target::AccordionDisabled), [
                    Observation::Shown(Target::AccordionContentAnswer, true),
                    Observation::Shown(Target::AccordionAccountAnswer, true),
                ],
                returning_from_accordion_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::Accordion),
                ],
            }
            BREADCRUMB {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryNavigation), [],
                _ => Action::Enter(Target::Breadcrumb), [],
                choosing_documents_reports_the_selection => Action::Enter(Target::BreadcrumbDocuments), [
                    Observation::Text(Target::BreadcrumbResult, "Selected: Documents"),
                ],
                choosing_projects_replaces_documents => Action::Enter(Target::BreadcrumbProjects), [
                    Observation::Text(Target::BreadcrumbResult, "Selected: Projects"),
                ],
                choosing_current_replaces_the_report => Action::Enter(Target::BreadcrumbCurrent), [
                    Observation::Text(Target::BreadcrumbResult, "Selected: Current"),
                ],
                returning_from_breadcrumb_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::Breadcrumb),
                ],
            }
            COLLAPSIBLE {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryNavigation), [],
                _ => Action::ScrollTo(Target::ComponentResultsScroll, Target::CollapsibleOuter), [],
                _ => Action::Enter(Target::CollapsibleOuter), [],
                opening_nested_section_shows_its_content => Action::Enter(Target::CollapsibleInner), [
                    Observation::Shown(Target::CollapsibleInnerContent, true),
                ],
                closing_outer_section_hides_its_child => Action::Enter(Target::CollapsibleOuter), [
                    Observation::Shown(Target::CollapsibleInner, false),
                ],
                reopening_outer_section_restores_the_open_child => Action::Enter(Target::CollapsibleOuter), [
                    Observation::Shown(Target::CollapsibleInnerContent, true),
                ],
                resetting_collapsible_hides_the_child => Action::Enter(Target::CollapsibleReset), [
                    Observation::Shown(Target::CollapsibleInner, false),
                ],
                _ => Action::Enter(Target::Collapsible), [
                    Observation::Shown(Target::CollapsibleOrder, true),
                    Observation::Shown(Target::CollapsibleOuter, false),
                ],
                returning_from_collapsible_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::Collapsible),
                ],
            }
            DOCK {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryNavigation), [],
                _ => Action::Enter(Target::Dock), [],
                dragging_explorer_moves_it_to_editor => Action::Drag(Target::DockExplorer, Target::DockSplit), [
                    Observation::Text(Target::DockResult, "Explorer moved to Editor"),
                    Observation::Shown(Target::DockExplorer, false),
                ],
                closing_bottom_dock_hides_terminal => Action::Enter(Target::DockBottom), [
                    Observation::Shown(Target::DockTerminal, false),
                ],
                _ => Action::Enter(Target::DockBottom), [],
                opening_problems_shows_the_problems_pane => Action::Enter(Target::DockProblems), [
                    Observation::Shown(Target::DockProblemsPane, true),
                ],
                resetting_dock_restores_explorer_and_search => Action::Enter(Target::DockReset), [
                    Observation::Text(Target::DockResult, "Explorer and Search"),
                    Observation::Shown(Target::DockExplorer, true),
                ],
                returning_from_dock_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::Dock),
                ],
            }
            GRID_LAYOUT {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryNavigation), [],
                _ => Action::Enter(Target::GridLayout), [],
                dragging_with_grid_editing_off_leaves_it_ready => Action::Drag(Target::GridLayoutActivity, Target::GridLayoutDrop), [
                    Observation::Text(Target::GridLayoutResult, "Ready"),
                ],
                _ => Action::Enter(Target::GridLayoutEdit), [],
                dropping_a_tile_on_an_occupied_cell_leaves_it_ready => Action::Drag(Target::GridLayoutActivity, Target::GridLayoutOccupied), [
                    Observation::Text(Target::GridLayoutResult, "Ready"),
                ],
                dropping_a_tile_on_a_free_cell_moves_it => Action::Drag(Target::GridLayoutActivity, Target::GridLayoutDrop), [
                    Observation::Text(Target::GridLayoutResult, "Tile moved"),
                ],
                _ => Action::Enter(Target::GridLayoutColumns), [],
                resetting_the_grid_returns_to_ready => Action::Enter(Target::GridLayoutReset), [
                    Observation::Text(Target::GridLayoutResult, "Ready"),
                ],
                returning_from_grid_layout_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::GridLayout),
                ],
            }
            GROUP_BOX {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryNavigation), [],
                group_box_exposes_its_title_and_both_choices => Action::Enter(Target::GroupBox), [
                    Observation::AccessibleText("Email notifications", true),
                    Observation::AccessibleText("New messages", true),
                    Observation::AccessibleText("Weekly summaries", true),
                ],
                enabling_new_messages_checks_its_choice => Action::Enter(Target::GroupBoxNotices), [
                    Observation::Checked(Target::GroupBoxNotices, true),
                ],
                resetting_group_choices_restores_notices_and_summaries => Action::Enter(Target::GroupBoxReset), [
                    Observation::Checked(Target::GroupBoxNotices, false),
                    Observation::Checked(Target::GroupBoxSummaries, true),
                ],
                returning_from_group_box_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::GroupBox),
                ],
            }
            RESIZABLE {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryNavigation), [],
                _ => Action::Enter(Target::Resizable), [],
                compact_resize_displays_the_smaller_width => Action::Enter(Target::ResizableCompact), [
                    Observation::Text(Target::ResizableWidth, "140"),
                ],
                _ => Action::Focus(Target::ResizableDivider), [],
                end_on_the_resize_divider_displays_the_maximum => Action::Key(Key::End), [
                    Observation::Text(Target::ResizableWidth, "320"),
                ],
                resetting_the_divider_displays_the_initial_width => Action::Enter(Target::ResizableReset), [
                    Observation::Text(Target::ResizableWidth, "220"),
                ],
                returning_from_resizable_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::Resizable),
                ],
            }
            SEPARATOR {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryNavigation), [],
                separator_exposes_contextual_and_horizontal_samples => Action::Enter(Target::Separator), [
                    Observation::Shown(Target::SeparatorContextual, true),
                    Observation::Shown(Target::SeparatorHorizontalSample, true),
                    Observation::AccessibleText("Section", true),
                ],
                _ => Action::Focus(Target::SeparatorOverview), [],
                tab_crosses_separator_to_documentation => Action::Key(Key::Tab), [
                    Observation::Focused(Target::SeparatorDocs),
                ],
                activating_documentation_reports_the_selection => Action::Enter(Target::SeparatorDocs), [
                    Observation::Text(Target::SeparatorResult, "Selected Documentation"),
                ],
                resetting_separator_clears_the_action_result => Action::Enter(Target::SeparatorReset), [
                    Observation::Text(Target::SeparatorResult, "Choose an action"),
                ],
                returning_from_separator_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::Separator),
                ],
            }
            SHELL {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryNavigation), [],
                _ => Action::Enter(Target::Shell), [],
                choosing_events_replaces_activity => Action::Enter(Target::ShellEvents), [
                    Observation::Shown(Target::ShellEventsFeed, true),
                    Observation::Shown(Target::ShellActivityFeed, false),
                    Observation::Text(Target::ShellChanges, "1"),
                ],
                reselecting_events_keeps_one_feed_change => Action::Enter(Target::ShellEvents), [
                    Observation::Text(Target::ShellChanges, "1"),
                    Observation::Shown(Target::ShellEventsFeed, true),
                    Observation::Shown(Target::ShellActivityFeed, false),
                ],
                resetting_shell_restores_activity_and_zero_changes => Action::Enter(Target::ShellReset), [
                    Observation::Text(Target::ShellChanges, "0"),
                    Observation::Shown(Target::ShellActivityFeed, true),
                ],
                returning_from_shell_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::Shell),
                ],
            }
            SIDEBAR {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryNavigation), [],
                _ => Action::Enter(Target::Sidebar), [],
                choosing_notes_shows_research_notes => Action::Enter(Target::SidebarNotes), [
                    Observation::Text(Target::SidebarCurrent, "Research notes"),
                ],
                _ => Action::Enter(Target::SidebarToggle), [],
                changing_sidebar_mode_while_closed_keeps_notes_hidden => Action::Enter(Target::SidebarMode), [
                    Observation::Shown(Target::SidebarNotes, false),
                ],
                reopening_sidebar_keeps_notes_header_and_footer => Action::Enter(Target::SidebarToggle), [
                    Observation::Text(Target::SidebarCurrent, "Research notes"),
                    Observation::Shown(Target::SidebarHeader, true),
                    Observation::Shown(Target::SidebarFooter, true),
                ],
                resetting_sidebar_returns_home => Action::Enter(Target::SidebarReset), [
                    Observation::Text(Target::SidebarCurrent, "Home"),
                ],
                returning_from_sidebar_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::Sidebar),
                ],
            }
            STATUS_BAR {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryNavigation), [],
                _ => Action::Enter(Target::StatusBar), [],
                moving_status_to_end_hides_language => Action::Enter(Target::StatusBarEnd), [
                    Observation::Shown(Target::StatusBarLanguage, false),
                ],
                resetting_status_bar_shows_language => Action::Enter(Target::StatusBarReset), [
                    Observation::Shown(Target::StatusBarLanguage, true),
                ],
                returning_from_status_bar_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::StatusBar),
                ],
            }
            TABS {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryNavigation), [],
                _ => Action::Enter(Target::Tabs), [],
                selecting_details_counts_one_tab_change => Action::Enter(Target::TabsDetails), [
                    Observation::Text(Target::TabsSelectionCount, "Tab changes: 1"),
                ],
                narrowing_tabs_moves_details_out_of_the_strip => Action::Resize(Viewport::CompactTabs), [
                    Observation::Shown(Target::TabsDetails, false),
                ],
                _ => Action::Enter(Target::TabsMore), [],
                disabled_profile_rejects_activation => Action::Reject(Target::TabsProfile), [],
                reselecting_details_from_more_keeps_one_change => Action::Enter(Target::TabsDetails), [
                    Observation::Text(Target::TabsSelectionCount, "Tab changes: 1"),
                ],
                resetting_tabs_selects_overview_with_zero_changes => Action::Enter(Target::TabsReset), [
                    Observation::Text(Target::TabsSelected, "Overview is selected"),
                    Observation::Text(Target::TabsSelectionCount, "Tab changes: 0"),
                ],
                _ => Action::Resize(Viewport::Wide), [],
                returning_from_tabs_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::Tabs),
                ],
            }
            WELCOME {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryNavigation), [],
                _ => Action::Enter(Target::Welcome), [],
                _ => Action::Enter(Target::WelcomeOpen), [],
                _ => Action::Enter(Target::WelcomeOpen), [],
                _ => Action::Focus(Target::WelcomeParagraph1), [],
                _ => Action::Key(Key::SelectAll), [],
                _ => Action::ScrollIntroduction, [],
                copy_after_reopening_and_scrolling_welcome_keeps_the_selection => Action::Key(Key::Copy), [
                    Observation::ClipboardContains("Step 1."),
                ],
                resetting_welcome_hides_the_introduction => Action::Enter(Target::WelcomeReset), [
                    Observation::Shown(Target::WelcomeScroll, false),
                ],
                returning_from_welcome_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::Welcome),
                ],
            }
            REVEAL_TAB_FOCUS {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryNavigation), [],
                _ => Action::Enter(Target::RevealTabFocus), [],
                typing_in_the_first_focus_field_keeps_the_draft => Action::Type(Target::RevealTabFocusField1, "saved"), [
                    Observation::Draft(Target::RevealTabFocusField1, "saved"),
                ],
                resetting_the_focus_example_clears_the_draft => Action::Enter(Target::RevealTabFocusReset), [
                    Observation::Draft(Target::RevealTabFocusField1, ""),
                ],
                returning_from_reveal_tab_focus_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::RevealTabFocus),
                ],
            }
            AVATAR {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Type(Target::ComponentSearch, "avatar"), [],
                failed_portrait_uses_jasons_initials => Action::Enter(Target::AvatarFail), [
                    Observation::Fallback(Target::AvatarJason, "JL"),
                ],
                resetting_avatars_clears_the_fallback => Action::Enter(Target::AvatarReset), [
                    Observation::NoFallback(Target::AvatarJason),
                ],
                opening_avatar_shows_the_ellipsis => Action::Enter(Target::Avatar), [
                    Observation::Text(Target::AvatarEllipsis, "⋯"),
                ],
                returning_from_avatar_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::Avatar),
                ],
            }
            BADGE {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryVisuals), [Observation::Text(Target::BadgeUnread, "3")],
                high_unread_count_caps_the_badge_and_keeps_other_indicators => Action::Enter(Target::BadgeCount), [
                    Observation::Text(Target::BadgeUnread, "99+"),
                    Observation::Text(Target::BadgeAvailable, "●"),
                    Observation::Shown(Target::BadgePinned, true),
                ],
                _ => Action::Enter(Target::BadgeReset), [Observation::Text(Target::BadgeUnread, "3")],
                _ => Action::Enter(Target::Badge), [
                    Observation::Shown(Target::BadgeCount, false),
                    Observation::Text(Target::BadgeCurrentSize, "Size: Medium"),
                    Observation::Text(Target::BadgeFirstCount, "3"),
                    Observation::Text(Target::BadgeSecondCount, "99+"),
                ],
                _ => Action::Enter(Target::BadgeCurrentSize), [
                    Observation::Shown(Target::BadgeSizeLarge, true),
                ],
                choosing_large_keeps_both_badge_counts => Action::Enter(Target::BadgeSizeLarge), [
                    Observation::Text(Target::BadgeCurrentSize, "Size: Large"),
                    Observation::Text(Target::BadgeFirstCount, "3"),
                    Observation::Text(Target::BadgeSecondCount, "99+"),
                    Observation::Shown(Target::BadgeSizeLarge, false),
                ],
                returning_from_badge_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::Badge),
                ],
            }
            CAROUSEL {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryVisuals), [
                    Observation::Media(Target::CarouselVisits, Media::Visits),
                ],
                first_carousel_page_rejects_previous => Action::Reject(Target::CarouselPrevious), [],
                next_carousel_page_shows_the_trend => Action::Enter(Target::CarouselNext), [
                    Observation::Shown(Target::CarouselTrend, true),
                    Observation::Media(Target::CarouselTrend, Media::Trend),
                ],
                _ => Action::Enter(Target::CarouselPageThree), [],
                last_carousel_page_rejects_next_without_looping => Action::Reject(Target::CarouselNext), [],
                _ => Action::Enter(Target::CarouselLoop), [],
                looping_past_the_last_carousel_page_shows_visits => Action::Enter(Target::CarouselNext), [
                    Observation::Shown(Target::CarouselVisits, true),
                ],
                multiple_carousel_items_show_the_trend => Action::Enter(Target::CarouselMultiple), [
                    Observation::Shown(Target::CarouselTrend, true),
                ],
                resetting_carousel_restores_only_visits => Action::Enter(Target::CarouselReset), [
                    Observation::Shown(Target::CarouselVisits, true),
                    Observation::Shown(Target::CarouselTrend, false),
                ],
                _ => Action::Enter(Target::Carousel), [],
                returning_from_carousel_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::Carousel),
                ],
            }
            CAROUSEL_PREVIOUS {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryVisuals), [],
                _ => Action::Enter(Target::CarouselNext), [],
                previous_carousel_page_restores_the_visits_image => Action::Enter(Target::CarouselPrevious), [
                    Observation::Media(Target::CarouselVisits, Media::Visits),
                ],
            }
            CHART {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryVisuals), [],
                chart_starts_with_seven_visits_on_tuesday => Action::ScrollTo(Target::ComponentResultsScroll, Target::ChartUpdate), [
                    Observation::Text(Target::ChartTuesday, "Tuesday: 7"),
                    Observation::Contains(Target::ChartVisitSummary, "Tuesday: 7"),
                ],
                updating_chart_shows_nine_visits_in_its_value_and_summaries => Action::Enter(Target::ChartUpdate), [
                    Observation::Text(Target::ChartTuesday, "Tuesday: 9"),
                    Observation::Contains(Target::ChartVisitSummary, "Tuesday: 9"),
                ],
                resetting_chart_restores_seven_visits => Action::Enter(Target::ChartReset), [
                    Observation::Text(Target::ChartTuesday, "Tuesday: 7"),
                    Observation::Contains(Target::ChartVisitSummary, "Tuesday: 7"),
                ],
                opening_chart_shows_its_read_only_examples => Action::Enter(Target::Chart), [
                    Observation::Contains(Target::ChartRadarSummary, "Performance: 88"),
                    Observation::Shown(Target::ChartLinePlot, true),
                    Observation::Shown(Target::ChartAreaPlot, true),
                    Observation::Shown(Target::ChartStackedPlot, true),
                    Observation::Shown(Target::ChartPiePlot, true),
                    Observation::Shown(Target::ChartCandlesPlot, true),
                    Observation::Shown(Target::ChartFlowsPlot, true),
                ],
                returning_from_chart_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::Chart),
                ],
            }
            DESCRIPTION_LIST {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryVisuals), [],
                description_list_shows_the_file_details => Action::ScrollTo(Target::ComponentResultsScroll, Target::DescriptionListVertical), [
                    Observation::AccessibleText("Owner", true),
                    Observation::AccessibleText("Research group", true),
                    Observation::AccessibleText("3 MB", true),
                    Observation::Text(Target::DescriptionListSeparator, "File details"),
                ],
                _ => Action::Enter(Target::DescriptionListVertical), [],
                bordered_vertical_description_keeps_file_details => Action::Enter(Target::DescriptionListBordered), [
                    Observation::AccessibleText("Owner", true),
                    Observation::AccessibleText("Research group", true),
                    Observation::AccessibleText("3 MB", true),
                    Observation::Text(Target::DescriptionListSeparator, "File details"),
                ],
                resetting_description_list_keeps_file_details => Action::Enter(Target::DescriptionListReset), [
                    Observation::AccessibleText("Owner", true),
                    Observation::AccessibleText("Research group", true),
                    Observation::AccessibleText("3 MB", true),
                    Observation::Text(Target::DescriptionListSeparator, "File details"),
                ],
                _ => Action::Enter(Target::DescriptionList), [
                    Observation::Text(Target::DescriptionListName, "GPUI Component"),
                    Observation::Shown(Target::DescriptionListDetailReset, false),
                ],
                returning_from_description_list_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::DescriptionList),
                ],
            }
            ICON {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryVisuals), [],
                _ => Action::Enter(Target::Icon), [],
                _ => Action::Enter(Target::IconReplace), [],
                activating_search_after_changing_its_icon_opens_search => Action::Enter(Target::IconSearch), [
                    Observation::Text(Target::IconResult, "Search opened"),
                ],
                resetting_search_icon_returns_to_ready => Action::Enter(Target::IconReset), [
                    Observation::Text(Target::IconResult, "Ready"),
                ],
                returning_from_icon_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::Icon),
                ],
            }
            IMAGE {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryVisuals), [],
                _ => Action::Enter(Target::Image), [],
                failing_the_image_shows_an_unavailable_description => Action::Enter(Target::ImageFail), [
                    Observation::StartsWith(Target::ImageDescription, "Image unavailable."),
                ],
                retrying_the_failed_image_restores_visits => Action::Enter(Target::ImageRetry), [
                    Observation::Media(Target::ImageSample, Media::Visits),
                ],
                _ => Action::Enter(Target::ImageReset), [],
                returning_from_image_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::Image),
                ],
            }
            MARKER {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryVisuals), [],
                _ => Action::Enter(Target::Marker), [],
                marker_status_stays_readable_with_reduced_motion => Action::ReduceMotion, [
                    Observation::Text(Target::MarkerStatus, "Project files"),
                ],
                spinner_keeps_the_marker_status_readable => Action::Enter(Target::MarkerSpinner), [
                    Observation::Shown(Target::MarkerBusyIndicator, true),
                    Observation::Text(Target::MarkerStatus, "Project files"),
                ],
                shimmer_keeps_the_marker_status_readable => Action::Enter(Target::MarkerShimmer), [
                    Observation::Text(Target::MarkerStatus, "Project files"),
                ],
                resetting_marker_hides_busy_indicator_and_keeps_its_status => Action::Enter(Target::MarkerReset), [
                    Observation::Shown(Target::MarkerBusyIndicator, false),
                    Observation::Text(Target::MarkerStatus, "Project files"),
                ],
                returning_from_marker_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::Marker),
                ],
            }
            TAG {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryVisuals), [],
                danger_tag_starts_with_the_danger_label => Action::Enter(Target::Tag), [
                    Observation::Text(Target::TagDanger, "Danger"),
                ],
                changing_tag_appearance_keeps_the_danger_label => Action::Enter(Target::TagAppearance), [
                    Observation::Text(Target::TagDanger, "Danger"),
                ],
                resetting_tag_keeps_the_danger_label => Action::Enter(Target::TagReset), [
                    Observation::Text(Target::TagDanger, "Danger"),
                ],
                returning_from_tag_restores_its_component_card_focus => Action::Enter(Target::PanelBack), [
                    Observation::Focused(Target::Tag),
                ],
            }
            FOCUSED_COMMAND {
                _ => Action::Enter(Target::CatalogStories), [],
                focused_command_starts_in_english => Action::Enter(Target::FocusedCommand), [
                    Observation::Text(Target::FileCommand, "File"),
                ],
                _ => Action::Focus(Target::FileCommand), [],
                refreshing_the_list_shows_the_new_file => Action::Invoke(Target::RefreshFileList), [
                    Observation::Text(Target::NextFile, "Archive"),
                ],
                french_translates_the_command_and_preserves_focus => Action::Invoke(Target::LanguageFr), [
                    Observation::Text(Target::FileCommand, "Fichier"),
                    Observation::Focused(Target::FileCommand),
                ],
                enter_on_the_focused_french_command_opens_its_menu_once => Action::Key(Key::Enter), [
                    Observation::Text(Target::FileMenuCount, "Ouvertures du menu Fichier : 1"),
                ],
                _ => Action::Invoke(Target::LanguageEn), [],
                returning_from_focused_command_restores_its_story_card_focus => Action::Enter(Target::ShowCatalog), [
                    Observation::Focused(Target::FocusedCommand),
                ],
            }
            MISSING_COMMAND {
                _ => Action::Enter(Target::CatalogStories), [],
                _ => Action::Enter(Target::MissingCommand), [],
                missing_french_command_uses_the_english_label => Action::Enter(Target::LanguageFr), [
                    Observation::Text(Target::FileCommand, "File"),
                ],
                fallback_command_opens_its_menu_once => Action::Enter(Target::FileCommand), [
                    Observation::Text(Target::FileMenuCount, "Ouvertures du menu Fichier : 1"),
                ],
                _ => Action::Enter(Target::LanguageEn), [],
                returning_from_missing_command_restores_its_story_card_focus => Action::Enter(Target::ShowCatalog), [
                    Observation::Focused(Target::MissingCommand),
                ],
            }
            UPDATED_LIST {
                _ => Action::Enter(Target::CatalogStories), [],
                _ => Action::Enter(Target::UpdatedList), [],
                _ => Action::Enter(Target::LanguageFr), [],
                _ => Action::Focus(Target::FileCommand), [],
                _ => Action::Invoke(Target::RefreshFileList), [],
                updated_list_keeps_archive_and_the_french_command_focus => Action::Invoke(Target::LanguageFr), [
                    Observation::Text(Target::NextFile, "Archive"),
                    Observation::Text(Target::FileCommand, "Fichier"),
                    Observation::Focused(Target::FileCommand),
                ],
                _ => Action::Enter(Target::LanguageEn), [],
                returning_from_updated_list_restores_its_story_card_focus => Action::Enter(Target::ShowCatalog), [
                    Observation::Focused(Target::UpdatedList),
                ],
            }
            CONCURRENT_LIST {
                _ => Action::Enter(Target::CatalogStories), [],
                _ => Action::Enter(Target::ConcurrentList), [],
                _ => Action::Focus(Target::FileCommand), [],
                _ => Action::Invoke(Target::RefreshFileList), [],
                concurrent_list_refresh_and_translation_keep_the_french_command_focus => Action::Invoke(Target::LanguageFr), [
                    Observation::Text(Target::NextFile, "Archive"),
                    Observation::Text(Target::FileCommand, "Fichier"),
                    Observation::Focused(Target::FileCommand),
                ],
                _ => Action::Enter(Target::LanguageEn), [],
                returning_from_concurrent_list_restores_its_story_card_focus => Action::Enter(Target::ShowCatalog), [
                    Observation::Focused(Target::ConcurrentList),
                ],
            }
            PHOTO_ORDER {
                _ => Action::Enter(Target::CatalogStories), [],
                _ => Action::Enter(Target::PhotoOrder), [],
                japanese_orders_the_photo_counter_and_selection_text => Action::Enter(Target::LanguageJa), [
                    Observation::Text(Target::PhotoCounter, "5枚中2枚目"),
                    Observation::Text(Target::SelectedPhoto, "選択中の写真：2枚目"),
                ],
                _ => Action::Enter(Target::LanguageEn), [],
                returning_from_photo_order_restores_its_story_card_focus => Action::Enter(Target::ShowCatalog), [
                    Observation::Focused(Target::PhotoOrder),
                ],
            }
            PRIVATE_NAME {
                _ => Action::Enter(Target::CatalogStories), [],
                _ => Action::Enter(Target::PrivateName), [],
                french_keeps_the_private_file_name_verbatim => Action::Enter(Target::LanguageFr), [
                    Observation::Text(Target::PrivateFileName, "File {draft}"),
                ],
                _ => Action::Enter(Target::LanguageEn), [],
                returning_from_private_name_restores_its_story_card_focus => Action::Enter(Target::ShowCatalog), [
                    Observation::Focused(Target::PrivateName),
                ],
            }
            MISSING_COUNTER {
                _ => Action::Enter(Target::CatalogStories), [],
                _ => Action::Enter(Target::MissingCounter), [],
                missing_counter_translation_keeps_english_and_translates_file => Action::Enter(Target::LanguageFr), [
                    Observation::Text(Target::PhotoCounter, "Photo 2 of 5"),
                    Observation::Text(Target::FileCommand, "Fichier"),
                ],
                _ => Action::Enter(Target::LanguageEn), [],
                returning_from_missing_counter_restores_its_story_card_focus => Action::Enter(Target::ShowCatalog), [
                    Observation::Focused(Target::MissingCounter),
                ],
            }
            WORKSPACE_RETURN {
                _ => Action::Enter(Target::CatalogStories), [],
                _ => Action::Enter(Target::WorkspaceReturn), [],
                _ => Action::Type(Target::WorkspaceNotesDraft, "keep this note"), [],
                switching_to_photos_hides_the_notes_draft => Action::Enter(Target::WorkspaceTabPhotos), [
                    Observation::Shown(Target::WorkspaceNotesDraft, false),
                ],
                returning_to_notes_keeps_the_draft_and_counts_two_changes => Action::Enter(Target::WorkspaceTabNotes), [
                    Observation::Draft(Target::WorkspaceNotesDraft, "keep this note"),
                    Observation::Focused(Target::WorkspaceTabNotes),
                    Observation::Text(Target::WorkspaceSelections, "Tab changes: 2"),
                ],
                returning_from_workspace_return_restores_its_story_card_focus => Action::Enter(Target::ShowCatalog), [
                    Observation::Focused(Target::WorkspaceReturn),
                ],
            }
            WORKSPACE_OVERFLOW {
                _ => Action::Enter(Target::CatalogStories), [],
                _ => Action::Enter(Target::WorkspaceOverflow), [],
                _ => Action::Enter(Target::WorkspaceTabPhotos), [],
                _ => Action::Enter(Target::WorkspaceMore), [],
                selecting_notes_from_overflow_closes_the_menu_and_counts_two_changes => Action::Enter(Target::WorkspaceOverflowNotes), [
                    Observation::Shown(Target::WorkspaceNotesPanel, true),
                    Observation::Shown(Target::WorkspaceMenu, false),
                    Observation::Text(Target::WorkspaceSelections, "Tab changes: 2"),
                ],
                returning_from_workspace_overflow_restores_its_story_card_focus => Action::Enter(Target::ShowCatalog), [
                    Observation::Focused(Target::WorkspaceOverflow),
                ],
            }
            WORKSPACE_NARROW {
                _ => Action::Enter(Target::CatalogStories), [],
                narrow_workspace_example_starts_with_notes_selected => Action::Enter(Target::WorkspaceNarrow), [
                    Observation::Selected(Target::WorkspaceTabNotes, true),
                    Observation::Shown(Target::WorkspaceNotesPanel, true),
                ],
                returning_from_workspace_narrow_restores_its_story_card_focus => Action::Enter(Target::ShowCatalog), [
                    Observation::Focused(Target::WorkspaceNarrow),
                ],
            }
            VISUAL_NEXT_IMAGE {
                _ => Action::Enter(Target::CatalogStories), [],
                _ => Action::Enter(Target::VisualNextImage), [],
                next_image_shows_the_trend_and_its_description => Action::Enter(Target::VisualNext), [
                    Observation::Media(Target::VisualImage, Media::Trend),
                    Observation::Text(Target::VisualDescription, "A line chart that trends upward across five days."),
                ],
                next_after_trend_shows_image_three => Action::Enter(Target::VisualNext), [
                    Observation::Text(Target::VisualPosition, "Image 3 of 3"),
                ],
                third_visual_image_rejects_next => Action::Reject(Target::VisualNext), [],
                _ => Action::Enter(Target::VisualPrevious), [],
                returning_after_trend_shows_image_one => Action::Enter(Target::VisualPrevious), [
                    Observation::Text(Target::VisualPosition, "Image 1 of 3"),
                ],
                changing_the_chart_updates_its_description => Action::Enter(Target::VisualChange), [
                    Observation::Contains(Target::VisualDescription, "Tuesday 9"),
                ],
                returning_from_visual_next_image_restores_its_story_card_focus => Action::Enter(Target::ShowCatalog), [
                    Observation::Focused(Target::VisualNextImage),
                ],
            }
            VISUAL_DESCRIPTION {
                _ => Action::Enter(Target::CatalogStories), [],
                _ => Action::Enter(Target::VisualDescription), [],
                missing_image_keeps_the_trend_description => Action::Enter(Target::VisualNext), [
                    Observation::Media(Target::VisualImage, Media::Unavailable),
                    Observation::Text(Target::VisualDescription, "A line chart that trends upward across five days."),
                ],
                next_after_missing_description_image_shows_image_three => Action::Enter(Target::VisualNext), [
                    Observation::Text(Target::VisualPosition, "Image 3 of 3"),
                ],
                third_description_image_rejects_next => Action::Reject(Target::VisualNext), [],
                _ => Action::Enter(Target::VisualPrevious), [],
                returning_after_missing_description_image_shows_image_one => Action::Enter(Target::VisualPrevious), [
                    Observation::Text(Target::VisualPosition, "Image 1 of 3"),
                ],
                returning_from_visual_description_restores_its_story_card_focus => Action::Enter(Target::ShowCatalog), [
                    Observation::Focused(Target::VisualDescription),
                ],
            }
            VISUAL_RECOVERY {
                _ => Action::Enter(Target::CatalogStories), [],
                _ => Action::Enter(Target::VisualRecovery), [],
                recovery_example_shows_a_description_for_the_missing_trend => Action::Enter(Target::VisualNext), [
                    Observation::Media(Target::VisualImage, Media::Unavailable),
                    Observation::Text(Target::VisualDescription, "A line chart that trends upward across five days."),
                ],
                next_after_missing_recovery_image_shows_image_three => Action::Enter(Target::VisualNext), [
                    Observation::Text(Target::VisualPosition, "Image 3 of 3"),
                ],
                third_recovery_image_rejects_next => Action::Reject(Target::VisualNext), [],
                _ => Action::Enter(Target::VisualPrevious), [],
                returning_after_missing_recovery_image_shows_image_one => Action::Enter(Target::VisualPrevious), [
                    Observation::Text(Target::VisualPosition, "Image 1 of 3"),
                ],
                returning_from_visual_recovery_restores_its_story_card_focus => Action::Enter(Target::ShowCatalog), [
                    Observation::Focused(Target::VisualRecovery),
                ],
            }
            COLLAPSIBLE_REJECTION {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::ScrollTo(Target::ComponentResultsScroll, Target::CollapsibleOuter), [],
                collapsed_outer_section_rejects_child_activation => Action::Reject(Target::CollapsibleInner), [],
                _ => Action::Enter(Target::CollapsibleOuter), [],
                opening_child_after_its_parent_reveals_child_content => Action::Enter(Target::CollapsibleInner), [
                    Observation::Shown(Target::CollapsibleInnerContent, true),
                ],
                _ => Action::Enter(Target::CollapsibleOuter), [],
                closing_outer_section_rejects_child_activation_again => Action::Reject(Target::CollapsibleInner), [],
            }
            WORKSPACE_WIDTH {
                _ => Action::Enter(Target::CatalogStories), [],
                _ => Action::Enter(Target::WorkspaceNarrow), [],
                wide_workspace_focuses_notes_with_no_overflow => Action::Focus(Target::WorkspaceTabNotes), [
                    Observation::Shown(Target::WorkspaceMore, false),
                    Observation::Shown(Target::WorkspaceNotesPanel, true),
                ],
                narrowing_workspace_moves_focus_to_more => Action::Resize(Viewport::CompactWorkspace), [
                    Observation::Focused(Target::WorkspaceMore),
                ],
                _ => Action::Enter(Target::WorkspaceMore), [],
                reselecting_notes_after_narrowing_keeps_zero_changes => Action::Enter(Target::WorkspaceTabNotes), [
                    Observation::Shown(Target::WorkspaceNotesPanel, true),
                    Observation::Text(Target::WorkspaceSelections, "Tab changes: 0"),
                ],
                _ => Action::Resize(Viewport::Wide), [],
                widening_workspace_makes_notes_focusable_without_overflow => Action::Focus(Target::WorkspaceTabNotes), [
                    Observation::Shown(Target::WorkspaceMore, false),
                ],
            }
            CHART_PREVIEW {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Type(Target::ComponentSearch, "chart"), [],
                _ => Action::Focus(Target::GalleryChartSignedPlot), [],
                right_on_chart_preview_selects_an_accessible_guide => Action::Key(Key::Right), [
                    Observation::Guide(Target::GalleryChartSignedPlot),
                ],
            }
            COMPONENT_SCROLL {
                _ => Action::Resize(Viewport::ShortComponents), [],
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::GalleryCategory), [],
                _ => Action::Enter(Target::CategoryVisuals), [],
                filtering_visuals_excludes_accordion => Action::Type(Target::ComponentSearch, "a"), [
                    Observation::Shown(Target::GalleryCardAccordion, false),
                ],
                _ => Action::ScrollTo(Target::ComponentResultsScroll, Target::Image), [],
                clicking_the_scrolled_image_arrow_opens_image_details => Action::Pointer(Target::Image), [
                    Observation::Shown(Target::ImageDemo, true),
                ],
                returning_to_components_keeps_the_filter_and_image_focus => Action::Enter(Target::PanelBack), [
                    Observation::Value(Target::ComponentSearch, "a"),
                    Observation::Focused(Target::Image),
                    Observation::Shown(Target::GalleryCardAccordion, false),
                ],
            }
            STORY_SCROLL {
                _ => Action::Enter(Target::CatalogStories), [],
                _ => Action::Resize(Viewport::ShortStories), [],
                _ => Action::Type(Target::StorySearch, "a"), [],
                _ => Action::ScrollTo(Target::StoryResultsScroll, Target::VisualRecovery), [],
                clicking_the_scrolled_recovery_card_opens_its_story => Action::Pointer(Target::VisualRecovery), [
                    Observation::Shown(Target::VisualCase, true),
                ],
                returning_to_stories_keeps_the_filter_and_recovery_focus => Action::Enter(Target::ShowCatalog), [
                    Observation::Value(Target::StorySearch, "a"),
                    Observation::Focused(Target::VisualRecovery),
                ],
            }
            IMAGE_DETAIL {
                _ => Action::Enter(Target::CatalogComponents), [],
                _ => Action::Enter(Target::Image), [],
                next_detail_image_shows_the_trend => Action::Enter(Target::ImageNext), [
                    Observation::Media(Target::ImageSample, Media::Trend),
                ],
                failing_the_second_detail_image_shows_its_unavailable_description => Action::Enter(Target::ImageFail), [
                    Observation::StartsWith(Target::ImageDescription, "Image unavailable."),
                ],
                next_after_the_failed_detail_image_shows_shares => Action::Enter(Target::ImageNext), [
                    Observation::Media(Target::ImageSample, Media::Shares),
                ],
                previous_from_shares_returns_to_the_failed_image => Action::Enter(Target::ImagePrevious), [
                    Observation::Media(Target::ImageSample, Media::Unavailable),
                ],
                previous_from_the_failed_image_returns_to_visits => Action::Enter(Target::ImagePrevious), [
                    Observation::Media(Target::ImageSample, Media::Visits),
                ],
            }
            TABS_PREVIEW {
                tabs_preview_excludes_more_and_profile => Action::Enter(Target::CatalogComponents), [
                    Observation::Shown(Target::GalleryTabsMore, false),
                    Observation::Shown(Target::GalleryTabsProfile, false),
                ],
                selecting_details_in_tabs_preview_updates_the_selection => Action::Enter(Target::GalleryTabsDetails), [
                    Observation::Text(Target::GalleryTabsSelected, "Details is selected"),
                ],
                opening_tabs_detail_shows_profile => Action::Enter(Target::Tabs), [
                    Observation::Shown(Target::TabsProfile, true),
                ],
            }
            RETURN_LANGUAGE {
                _ => Action::Enter(Target::CatalogStories), [],
                _ => Action::Enter(Target::FocusedCommand), [],
                french_localizes_the_story_return_label => Action::Invoke(Target::LanguageFr), [
                    Observation::Text(Target::ShowCatalog, "Retour aux scénarios"),
                ],
                japanese_localizes_the_story_return_label => Action::Invoke(Target::LanguageJa), [
                    Observation::Text(Target::ShowCatalog, "シナリオに戻る"),
                ],
                arabic_localizes_the_story_return_label => Action::Invoke(Target::LanguageAr), [
                    Observation::Text(Target::ShowCatalog, "العودة إلى القصص"),
                ],
                english_restores_the_story_return_label => Action::Invoke(Target::LanguageEn), [
                    Observation::Text(Target::ShowCatalog, "Back to stories"),
                ],
                localized_return_restores_command_card_focus_and_story_search => Action::Enter(Target::ShowCatalog), [
                    Observation::Focused(Target::FocusedCommand),
                    Observation::Shown(Target::StorySearch, true),
                ],
            }
            REVEAL_FOCUS_TRAVERSAL {
                _ => Action::Enter(Target::CatalogComponents), [],
                last_focus_field_starts_outside_the_view => Action::Enter(Target::RevealTabFocus), [
                    Observation::InView(Target::RevealTabFocusField14, false),
                ],
                _ => Action::Focus(Target::RevealTabFocusField1), [],
                tab_forward_focuses_and_reveals_field_2 => Action::Key(Key::Tab), [
                    Observation::Focused(Target::RevealTabFocusField2),
                    Observation::InView(Target::RevealTabFocusField2, true),
                ],
                tab_forward_focuses_and_reveals_field_3 => Action::Key(Key::Tab), [
                    Observation::Focused(Target::RevealTabFocusField3),
                    Observation::InView(Target::RevealTabFocusField3, true),
                ],
                tab_forward_focuses_and_reveals_field_4 => Action::Key(Key::Tab), [
                    Observation::Focused(Target::RevealTabFocusField4),
                    Observation::InView(Target::RevealTabFocusField4, true),
                ],
                tab_forward_focuses_and_reveals_field_5 => Action::Key(Key::Tab), [
                    Observation::Focused(Target::RevealTabFocusField5),
                    Observation::InView(Target::RevealTabFocusField5, true),
                ],
                tab_forward_focuses_and_reveals_field_6 => Action::Key(Key::Tab), [
                    Observation::Focused(Target::RevealTabFocusField6),
                    Observation::InView(Target::RevealTabFocusField6, true),
                ],
                tab_forward_focuses_and_reveals_field_7 => Action::Key(Key::Tab), [
                    Observation::Focused(Target::RevealTabFocusField7),
                    Observation::InView(Target::RevealTabFocusField7, true),
                ],
                tab_forward_focuses_and_reveals_field_8 => Action::Key(Key::Tab), [
                    Observation::Focused(Target::RevealTabFocusField8),
                    Observation::InView(Target::RevealTabFocusField8, true),
                ],
                tab_forward_focuses_and_reveals_field_9 => Action::Key(Key::Tab), [
                    Observation::Focused(Target::RevealTabFocusField9),
                    Observation::InView(Target::RevealTabFocusField9, true),
                ],
                tab_forward_focuses_and_reveals_field_10 => Action::Key(Key::Tab), [
                    Observation::Focused(Target::RevealTabFocusField10),
                    Observation::InView(Target::RevealTabFocusField10, true),
                ],
                tab_forward_focuses_and_reveals_field_11 => Action::Key(Key::Tab), [
                    Observation::Focused(Target::RevealTabFocusField11),
                    Observation::InView(Target::RevealTabFocusField11, true),
                ],
                tab_forward_focuses_and_reveals_field_12 => Action::Key(Key::Tab), [
                    Observation::Focused(Target::RevealTabFocusField12),
                    Observation::InView(Target::RevealTabFocusField12, true),
                ],
                tab_forward_focuses_and_reveals_field_13 => Action::Key(Key::Tab), [
                    Observation::Focused(Target::RevealTabFocusField13),
                    Observation::InView(Target::RevealTabFocusField13, true),
                ],
                tab_forward_focuses_and_reveals_field_14 => Action::Key(Key::Tab), [
                    Observation::Focused(Target::RevealTabFocusField14),
                    Observation::InView(Target::RevealTabFocusField14, true),
                ],
                tab_back_focuses_and_reveals_field_13 => Action::Key(Key::ShiftTab), [
                    Observation::Focused(Target::RevealTabFocusField13),
                    Observation::InView(Target::RevealTabFocusField13, true),
                ],
                tab_back_focuses_and_reveals_field_12 => Action::Key(Key::ShiftTab), [
                    Observation::Focused(Target::RevealTabFocusField12),
                    Observation::InView(Target::RevealTabFocusField12, true),
                ],
                tab_back_focuses_and_reveals_field_11 => Action::Key(Key::ShiftTab), [
                    Observation::Focused(Target::RevealTabFocusField11),
                    Observation::InView(Target::RevealTabFocusField11, true),
                ],
                tab_back_focuses_and_reveals_field_10 => Action::Key(Key::ShiftTab), [
                    Observation::Focused(Target::RevealTabFocusField10),
                    Observation::InView(Target::RevealTabFocusField10, true),
                ],
                tab_back_focuses_and_reveals_field_9 => Action::Key(Key::ShiftTab), [
                    Observation::Focused(Target::RevealTabFocusField9),
                    Observation::InView(Target::RevealTabFocusField9, true),
                ],
                tab_back_focuses_and_reveals_field_8 => Action::Key(Key::ShiftTab), [
                    Observation::Focused(Target::RevealTabFocusField8),
                    Observation::InView(Target::RevealTabFocusField8, true),
                ],
                tab_back_focuses_and_reveals_field_7 => Action::Key(Key::ShiftTab), [
                    Observation::Focused(Target::RevealTabFocusField7),
                    Observation::InView(Target::RevealTabFocusField7, true),
                ],
                tab_back_focuses_and_reveals_field_6 => Action::Key(Key::ShiftTab), [
                    Observation::Focused(Target::RevealTabFocusField6),
                    Observation::InView(Target::RevealTabFocusField6, true),
                ],
                tab_back_focuses_and_reveals_field_5 => Action::Key(Key::ShiftTab), [
                    Observation::Focused(Target::RevealTabFocusField5),
                    Observation::InView(Target::RevealTabFocusField5, true),
                ],
                tab_back_focuses_and_reveals_field_4 => Action::Key(Key::ShiftTab), [
                    Observation::Focused(Target::RevealTabFocusField4),
                    Observation::InView(Target::RevealTabFocusField4, true),
                ],
                tab_back_focuses_and_reveals_field_3 => Action::Key(Key::ShiftTab), [
                    Observation::Focused(Target::RevealTabFocusField3),
                    Observation::InView(Target::RevealTabFocusField3, true),
                ],
                tab_back_focuses_and_reveals_field_2 => Action::Key(Key::ShiftTab), [
                    Observation::Focused(Target::RevealTabFocusField2),
                    Observation::InView(Target::RevealTabFocusField2, true),
                ],
                tab_back_focuses_and_reveals_field_1 => Action::Key(Key::ShiftTab), [
                    Observation::Focused(Target::RevealTabFocusField1),
                    Observation::InView(Target::RevealTabFocusField1, true),
                ],
            }
            PREVIEW_FOCUSED_COMMAND {
                showing_stories_displays_the_focused_command_preview => Action::Enter(Target::CatalogStories), [
                    Observation::Text(Target::StoryPreviewFocusedCommandSecondary, "Fichier"),
                ],
            }
            PREVIEW_MISSING_COMMAND {
                showing_stories_displays_the_missing_command_preview => Action::Enter(Target::CatalogStories), [
                    Observation::Text(Target::StoryPreviewMissingCommandFallback, "File"),
                ],
            }
            PREVIEW_UPDATED_LIST {
                showing_stories_displays_the_updated_list_preview => Action::Enter(Target::CatalogStories), [
                    Observation::Text(Target::StoryPreviewUpdatedListUpdate, "Archive"),
                ],
            }
            PREVIEW_CONCURRENT_LIST {
                showing_stories_displays_the_concurrent_list_preview => Action::Enter(Target::CatalogStories), [
                    Observation::Text(Target::StoryPreviewConcurrentListUpdate, "Archive"),
                ],
            }
            PREVIEW_PHOTO_ORDER {
                showing_stories_displays_the_photo_order_preview => Action::Enter(Target::CatalogStories), [
                    Observation::Text(Target::StoryPreviewPhotoOrderSecondary, "5枚中2枚目"),
                ],
            }
            PREVIEW_PRIVATE_NAME {
                showing_stories_displays_the_private_name_preview => Action::Enter(Target::CatalogStories), [
                    Observation::Text(Target::StoryPreviewPrivateNameValue, "File {draft}"),
                ],
            }
            PREVIEW_MISSING_COUNTER {
                showing_stories_displays_the_missing_counter_preview => Action::Enter(Target::CatalogStories), [
                    Observation::Text(Target::StoryPreviewMissingCounterFallback, "Photo 2 of 5"),
                ],
            }
            QUANTITY_RANGE {
                showing_stories_displays_the_quantity_range_hint => Action::Enter(Target::CatalogStories), [
                    Observation::Text(Target::StoryQuantityHintQuantityRange, "Enter a quantity from 1 to 2000."),
                ],
                opening_quantity_range_shows_the_same_hint => Action::Enter(Target::QuantityRange), [
                    Observation::Text(Target::QuantityFeedback, "Enter a quantity from 1 to 2000."),
                ],
                entering_2000_in_quantity_range_shows_the_receipt => Action::Type(Target::OrderQuantity, "2000"), [
                    Observation::Text(Target::OrderReceipt, "Order quantity: 2000"),
                ],
                returning_from_quantity_range_restores_its_story_card_focus => Action::Enter(Target::ShowCatalog), [
                    Observation::Focused(Target::QuantityRange),
                ],
            }
            QUANTITY_CORRECTION {
                showing_stories_displays_the_quantity_correction_hint => Action::Enter(Target::CatalogStories), [
                    Observation::Text(Target::StoryQuantityHintQuantityCorrection, "Enter a quantity from 1 to 2000."),
                ],
                opening_quantity_correction_shows_the_same_hint => Action::Enter(Target::QuantityCorrection), [
                    Observation::Text(Target::QuantityFeedback, "Enter a quantity from 1 to 2000."),
                ],
                entering_1_in_quantity_correction_shows_the_receipt => Action::Type(Target::OrderQuantity, "1"), [
                    Observation::Text(Target::OrderReceipt, "Order quantity: 1"),
                ],
                returning_from_quantity_correction_restores_its_story_card_focus => Action::Enter(Target::ShowCatalog), [
                    Observation::Focused(Target::QuantityCorrection),
                ],
            }
            QUANTITY_TRAILING_TEXT {
                showing_stories_displays_the_quantity_trailing_text_hint => Action::Enter(Target::CatalogStories), [
                    Observation::Text(Target::StoryQuantityHintQuantityTrailingText, "Enter a quantity from 1 to 2000."),
                ],
                opening_quantity_trailing_text_shows_the_same_hint => Action::Enter(Target::QuantityTrailingText), [
                    Observation::Text(Target::QuantityFeedback, "Enter a quantity from 1 to 2000."),
                ],
                entering_11_in_quantity_trailing_text_shows_the_receipt => Action::Type(Target::OrderQuantity, "11"), [
                    Observation::Text(Target::OrderReceipt, "Order quantity: 11"),
                ],
                returning_from_quantity_trailing_text_restores_its_story_card_focus => Action::Enter(Target::ShowCatalog), [
                    Observation::Focused(Target::QuantityTrailingText),
                ],
            }
        }
    };
}

pub(super) use sample_examples;
