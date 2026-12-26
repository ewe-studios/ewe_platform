//! State each Sidebar example beside its expected observations.

use super::{dsl::SidebarSteps, protocol::SidebarPanel};

pub(crate) use super::dsl::{Observation, Start, Step};

pub(super) async fn check_example<D: SidebarPanel>(driver: &mut D, steps: &[Step], index: usize) {
    let (prefix, remaining) = steps.split_at(index);
    let trigger = &remaining[0];
    let mut dsl = SidebarSteps::new(driver);
    dsl.given(prefix).await;
    let result = dsl.when(trigger).await;
    dsl.then(trigger, result).await;
}

macro_rules! sidebar_examples {
    ($register:ident) => {
        $register! {
            retained(Catalog) {
                _ => Type(ComponentSearch, "sidebar"), [];
                _ => Enter(GallerySidebarNotes), [Accepted(true)];
                opening_detail_keeps_the_preview_route =>
                    Enter(DetailEntry), [Accepted(true), Text(Current, "Research notes")];
                focusing_root_keeps_research_notes_selected =>
                    Focus(Root), [Accepted(true), Focused(Root),
                        Text(Current, "Research notes"), Text(Parent, "Research project")];
                collapsing_by_pointer_hides_the_header_and_keeps_the_route =>
                    Click(Toggle), [Hidden(Header), Text(Current, "Research notes")];
                _ => Enter(Options), [Accepted(true)];
                switching_to_offcanvas_hides_the_route_but_keeps_its_title =>
                    Enter(Mode), [Accepted(true), Hidden(Playground), Text(Current, "Research notes")];
                reopening_offcanvas_restores_the_visible_selection =>
                    Enter(Toggle), [Accepted(true), Text(Current, "Research notes"), Text(Parent, "Research project")];
                returning_to_the_gallery_keeps_the_preview_title =>
                    Enter(PanelBack), [Accepted(true), Text(GallerySidebarCurrent, "Research notes")];
                returning_to_detail_restores_the_nested_selection =>
                    Enter(DetailEntry), [Accepted(true), Text(Current, "Research notes")];
                choosing_the_parent_breadcrumb_opens_research_project =>
                    Enter(Parent), [Accepted(true), Text(Current, "Research project")];
                choosing_the_root_breadcrumb_selects_home =>
                    Enter(Root), [Accepted(true), Text(Current, "Home")];
            }
            routes(Detail) {
                _ => Enter(Options), [Accepted(true)];
                _ => Enter(ClickOpen), [Accepted(true)];
                models_selects_the_parent => Enter(Models), [Accepted(true), Route(Models, "Models")];
                genesis_selects_the_child => Enter(Genesis), [Accepted(true), Route(Genesis, "Genesis"),
                    Text(Parent, "Models"), Selected(Models, false)];
                explorer_selects_the_child => Enter(Explorer), [Accepted(true), Route(Explorer, "Explorer"),
                    Text(Parent, "Models"), Selected(Models, false)];
                quantum_pointer_input_keeps_explorer_selected =>
                    Click(Quantum), [Route(Explorer, "Explorer")];
                quantum_rejects_focus =>
                    Focus(Quantum), [Accepted(false), Route(Explorer, "Explorer")];
                quantum_rejects_invocation =>
                    Invoke(Quantum), [Accepted(false), Route(Explorer, "Explorer")];
                travel_pointer_input_keeps_explorer_selected =>
                    Click(Travel), [Route(Explorer, "Explorer")];
                travel_rejects_focus =>
                    Focus(Travel), [Accepted(false), Route(Explorer, "Explorer")];
                travel_rejects_invocation =>
                    Invoke(Travel), [Accepted(false), Route(Explorer, "Explorer")];
                documentation_selects_the_parent => Enter(Documentation), [Accepted(true), Route(Documentation, "Documentation")];
                introduction_selects_the_child => Enter(Introduction), [Accepted(true), Route(Introduction, "Introduction"),
                    Text(Parent, "Documentation"), Selected(Documentation, false)];
                get_started_selects_the_child => Enter(GetStarted), [Accepted(true), Route(GetStarted, "Get Started"),
                    Text(Parent, "Documentation"), Selected(Documentation, false)];
                tutorial_selects_the_child => Enter(Tutorial), [Accepted(true), Route(Tutorial, "Tutorial"),
                    Text(Parent, "Documentation"), Selected(Documentation, false)];
                changelog_selects_the_child => Enter(Changelog), [Accepted(true), Route(Changelog, "Changelog"),
                    Text(Parent, "Documentation"), Selected(Documentation, false)];
                settings_selects_the_parent => Enter(Settings), [Accepted(true), Route(Settings, "Settings")];
                general_selects_the_child => Enter(General), [Accepted(true), Route(General, "General"),
                    Text(Parent, "Settings"), Selected(Settings, false)];
                team_selects_the_child => Enter(Team), [Accepted(true), Route(Team, "Team"),
                    Text(Parent, "Settings"), Selected(Settings, false)];
                billing_selects_the_child => Enter(Billing), [Accepted(true), Route(Billing, "Billing"),
                    Text(Parent, "Settings"), Selected(Settings, false)];
                limits_selects_the_child => Enter(Limits), [Accepted(true), Route(Limits, "Limits"),
                    Text(Parent, "Settings"), Selected(Settings, false)];
                playground_selects_the_parent => Enter(Playground), [Accepted(true), Route(Playground, "Playground")];
                history_selects_the_child => Enter(History), [Accepted(true), Route(History, "History"),
                    Text(Parent, "Playground"), Selected(Playground, false)];
                starred_selects_the_child => Enter(Starred), [Accepted(true), Route(Starred, "Starred"),
                    Text(Parent, "Playground"), Selected(Playground, false)];
                playground_settings_selects_the_child => Enter(PlaygroundSettings), [Accepted(true),
                    Route(PlaygroundSettings, "Settings"), Text(Parent, "Playground"), Selected(Playground, false)];
                sales_opens_the_sales_and_marketing_route =>
                    Enter(Sales), [Accepted(true), Route(Sales, "Sales and Marketing")];
            }
            dynamic(Detail) {
                dynamic_children_start_hidden => Read, [Hidden(ChildA)];
                _ => Enter(Options), [Accepted(true)];
                _ => Click(Dynamic), [];
                selecting_child_a_shows_the_design_parent =>
                    Enter(ChildA), [Accepted(true), Route(ChildA, "Child A"),
                        Text(Parent, "Design Engineering")];
                selecting_child_b_shows_the_design_parent =>
                    Enter(ChildB), [Accepted(true), Route(ChildB, "Child B"),
                        Text(Parent, "Design Engineering")];
                clicking_notifications_keeps_child_b_selected =>
                    Click(Notifications), [Route(ChildB, "Child B")];
                _ => Focus(Notifications), [Accepted(true)];
                space_turns_notifications_off =>
                    Press(Space), [Checked(Notifications, false)];
                _ => Enter(Options), [Accepted(true)];
                removing_dynamic_children_selects_design_engineering =>
                    Enter(Dynamic), [Accepted(true), Hidden(ChildB), Route(Design, "Design Engineering")];
            }
            project(Detail) {
                _ => Click(NewProject), [];
                create_rejects_an_empty_project_name =>
                    Invoke(Create), [Accepted(false)];
                cancel_closes_the_project_prompt =>
                    Enter(Cancel), [Accepted(true), Hidden(ProjectName)];
                _ => Enter(NewProject), [Accepted(true)];
                _ => Type(ProjectName, "atlas"), [];
                create_adds_one_atlas_route =>
                    Enter(Create), [Accepted(true), Route(Created0, "atlas"), Hidden(Created1)];
                _ => Enter(Playground), [Accepted(true)];
                clicking_the_created_route_returns_to_atlas =>
                    Click(Created0), [Route(Created0, "atlas")];
                reset_removes_the_created_route =>
                    Enter(Reset), [Accepted(true), Hidden(Created0)];
            }
            workspace(Detail) {
                workspace_lists_three_counts_and_three_activities => Read, [
                    Text(SummaryProjects, "12"), Text(SummaryMembers, "28"),
                    Text(SummaryCompleted, "84%"), Text(SummaryReview, "Design review completed"),
                    Text(SummaryBrief, "Project brief updated"), Text(SummaryJoined, "Maya joined the workspace")];
                opening_the_company_menu_lists_three_companies =>
                    Enter(Company), [Accepted(true), Text(Twitter, "Twitter Inc."),
                        Text(Meta, "Meta Platforms"), Text(Google, "Google Inc.")];
                selecting_meta_updates_the_company_title =>
                    Enter(Meta), [Accepted(true), Text(Company, "Meta Platforms")];
            }
            disclosure(Detail) {
                selecting_models_keeps_its_children_closed =>
                    Enter(Models), [Accepted(true), Route(Models, "Models"), Hidden(Genesis)];
                _ => Click(ExpandModels), [];
                genesis_accepts_focus_after_pointer_disclosure =>
                    Focus(Genesis), [Accepted(true)];
                _ => Enter(Genesis), [Accepted(true)];
                closing_disclosure_hides_genesis_and_keeps_its_title =>
                    Enter(ExpandModels), [Accepted(true), Hidden(Genesis), Text(Current, "Genesis")];
                _ => Enter(Options), [Accepted(true)];
                _ => Enter(ClickOpen), [Accepted(true)];
                _ => Enter(Models), [Accepted(true)];
                genesis_accepts_focus_after_selecting_models_with_click_to_open =>
                    Focus(Genesis), [Accepted(true)];
                collapse_hides_disclosure_and_notifications =>
                    Enter(Toggle), [Accepted(true), Hidden(ExpandModels), Hidden(Notifications)];
                genesis_remains_focusable_in_compact_mode =>
                    Focus(Genesis), [Accepted(true)];
                _ => Enter(Toggle), [Accepted(true)];
                disclosure_accepts_focus_after_reopening =>
                    Focus(ExpandModels), [Accepted(true)];
                notifications_accepts_focus_after_reopening =>
                    Focus(Notifications), [Accepted(true)];
            }
            context(Detail) {
                _ => Focus(Playground), [Accepted(true)];
                shift_f10_shows_the_playground_about_command =>
                    Press(ContextMenu), [Text(ContextItem, "About")];
                dismissing_the_playground_command_keeps_playground =>
                    Enter(Dismiss), [Accepted(true), Hidden(ContextItem), Route(Playground, "Playground")];
                _ => Focus(History), [Accepted(true)];
                shift_f10_shows_the_history_context_label =>
                    Press(ContextMenu), [Text(ContextItem, "This is a label")];
                dismissing_the_history_command_keeps_playground =>
                    Enter(Dismiss), [Accepted(true), Hidden(ContextItem), Route(Playground, "Playground")];
            }
        }
    };
}

macro_rules! placement_examples {
    ($register:ident, $name:ident, $width:literal, $height:literal) => {
        $register! {
            $name(Sized($width, $height)) {
                _ => Click(Playground), [];
                _ => Enter(Options), [Accepted(true)];
                fixing_the_left_sidebar_hides_the_toggle_and_keeps_the_route =>
                    Enter(Fixed), [Accepted(true), Hidden(Toggle), Route(Playground, "Playground")];
                _ => Enter(Options), [Accepted(true)];
                _ => Enter(Icon), [Accepted(true)];
                collapsing_the_left_icon_rail_clears_the_toggle =>
                    Click(Toggle), [Selected(Toggle, false)];
                playground_is_focusable_in_the_left_icon_rail =>
                    Focus(Playground), [Accepted(true)];
                opening_the_left_icon_rail_keeps_playground =>
                    Enter(Toggle), [Accepted(true), Route(Playground, "Playground")];
                _ => Enter(Options), [Accepted(true)];
                _ => Enter(Right), [Accepted(true)];
                _ => Enter(Options), [Accepted(true)];
                fixing_the_right_sidebar_hides_the_toggle_and_keeps_the_route =>
                    Enter(Fixed), [Accepted(true), Hidden(Toggle), Route(Playground, "Playground")];
                _ => Enter(Options), [Accepted(true)];
                _ => Enter(Icon), [Accepted(true)];
                collapsing_the_right_icon_rail_clears_the_toggle =>
                    Click(Toggle), [Selected(Toggle, false)];
                playground_is_focusable_in_the_right_icon_rail =>
                    Focus(Playground), [Accepted(true)];
                opening_the_right_icon_rail_keeps_playground =>
                    Enter(Toggle), [Accepted(true), Route(Playground, "Playground")];
                reset_selects_playground_and_restores_the_left_setting =>
                    Enter(Reset), [Accepted(true), Route(Playground, "Playground")];
            }
        }
    };
}

pub(crate) use placement_examples;
pub(crate) use sidebar_examples;
