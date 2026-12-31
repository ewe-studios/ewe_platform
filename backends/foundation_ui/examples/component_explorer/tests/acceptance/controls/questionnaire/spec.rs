//! Define the Questionnaire acceptance scenarios shared across desktop modes.

use super::{
    dsl::QuestionnaireSteps,
    protocol::{Input, QuestionnairePanel, SizeChoice},
};

pub(super) struct QuestionnaireSpec<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: QuestionnairePanel> QuestionnaireSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open_questionnaire(&mut self) {
        let mut s = QuestionnaireSteps::new(self.panel);
        s.open().await;
        s.expect_text("questionnaire-flow-title", "What should we prototype next?")
            .await;
        assert_eq!(
            s.checked("questionnaire-flow-direction-delegation").await,
            Some(true)
        );
        assert_eq!(
            s.checked("questionnaire-flow-direction-question_prompts")
                .await,
            Some(false)
        );
        assert!(
            !s.has_node("questionnaire-flow-direction-both-description")
                .await
        );
        s.expect_text(
            "questionnaire-nav-current",
            "Current: direction · enabled items: 3 · complete: false",
        )
        .await;
        s.expect_text(
            "questionnaire-nav-actions",
            "Navigation: previous=false · next=true · skip=false · submit=false · can_confirm=true",
        )
        .await;
    }

    pub(super) async fn choose_question_prompts(&mut self) {
        let mut s = QuestionnaireSteps::new(self.panel);
        s.open().await;
        assert!(
            s.act(Input::Enter(
                "questionnaire-flow-direction-question_prompts"
            ))
            .await
        );
        // Single-choice selection holds for 150ms before advancing.
        assert_eq!(
            s.checked("questionnaire-flow-direction-question_prompts")
                .await,
            Some(true)
        );
        s.act(Input::AdvanceMs(150)).await;
        s.expect_text("questionnaire-flow-title", "Which tools do you use?")
            .await;

        assert!(s.act(Input::Enter("questionnaire-flow-previous")).await);
        s.expect_text("questionnaire-flow-title", "What should we prototype next?")
            .await;
        assert_eq!(
            s.checked("questionnaire-flow-direction-question_prompts")
                .await,
            Some(true)
        );
        assert_eq!(
            s.checked("questionnaire-flow-direction-delegation").await,
            Some(false)
        );

        assert!(s.act(Input::Enter("questionnaire-flow-confirm")).await);
        s.expect_text("questionnaire-flow-title", "Which tools do you use?")
            .await;
        assert_eq!(
            s.enabled("questionnaire-flow-tools-browser").await,
            Some(false)
        );
        assert_eq!(
            s.draft("questionnaire-flow-freeform").await.as_deref(),
            Some("Terminal")
        );

        assert!(s.act(Input::Enter("questionnaire-flow-tools-editor")).await);
        assert!(
            s.act(Input::Enter("questionnaire-flow-tools-terminal"))
                .await
        );
        assert_eq!(
            s.checked("questionnaire-flow-tools-editor").await,
            Some(true)
        );
        assert_eq!(
            s.checked("questionnaire-flow-tools-terminal").await,
            Some(true)
        );
        assert_eq!(
            s.checked("questionnaire-flow-tools-browser").await,
            Some(false)
        );
        assert!(
            !s.act(Input::Enter("questionnaire-flow-tools-browser"))
                .await
        );
        assert_eq!(
            s.draft("questionnaire-flow-freeform").await.as_deref(),
            Some("Terminal")
        );

        assert!(s.act(Input::Enter("questionnaire-flow-confirm")).await);
        s.expect_text(
            "questionnaire-flow-title",
            "What tone should the interface use?",
        )
        .await;
        assert!(s.act(Input::Enter("questionnaire-flow-skip")).await);
        s.expect_contains("questionnaire-nav-statuses", "tone: Skipped")
            .await;
        s.expect_contains("questionnaire-nav-current", "complete: true")
            .await;
    }

    pub(super) async fn internal_and_external_validation(&mut self) {
        let mut s = QuestionnaireSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("questionnaire-internal-confirm")).await);
        s.expect_text("questionnaire-internal-title", "Choose a public handle")
            .await;
        s.expect_text(
            "questionnaire-internal-error",
            "Choose an answer to continue.",
        )
        .await;

        assert!(
            s.act(Input::TypeText("questionnaire-internal-freeform", "ab"))
                .await
        );
        assert!(s.act(Input::Enter("questionnaire-internal-confirm")).await);
        s.expect_text(
            "questionnaire-internal-error",
            "Use at least three characters.",
        )
        .await;

        assert!(
            s.act(Input::Enter(
                "questionnaire-flow-direction-question_prompts"
            ))
            .await
        );
        s.act(Input::AdvanceMs(150)).await;
        assert!(s.act(Input::Enter("questionnaire-flow-previous")).await);

        assert!(s.act(Input::Enter("questionnaire-external-clear")).await);
        s.expect_text("questionnaire-external-status", "External error: none")
            .await;
        assert!(
            s.act(Input::Enter("questionnaire-external-workspace-personal"))
                .await
        );
        assert!(s.act(Input::Enter("questionnaire-external-apply")).await);
        s.expect_text(
            "questionnaire-external-error",
            "This workspace is not available.",
        )
        .await;
        assert_eq!(
            s.checked("questionnaire-external-workspace-personal").await,
            Some(true)
        );

        assert!(s.act(Input::Enter("questionnaire-external-fix")).await);
        s.expect_text("questionnaire-external-status", "External error: none")
            .await;
        assert_eq!(
            s.checked("questionnaire-external-workspace-team").await,
            Some(true)
        );
        s.expect_text(
            "questionnaire-external-submitted",
            "Submitted workspace: team",
        )
        .await;
        assert_eq!(
            s.checked("questionnaire-flow-direction-question_prompts")
                .await,
            Some(true)
        );
    }

    pub(super) async fn reset_complete_flow(&mut self) {
        let mut s = QuestionnaireSteps::new(self.panel);
        s.open().await;
        assert!(
            s.act(Input::Enter(
                "questionnaire-flow-direction-question_prompts"
            ))
            .await
        );
        s.act(Input::AdvanceMs(150)).await;
        assert!(s.act(Input::Enter("questionnaire-flow-reset")).await);
        s.expect_text("questionnaire-flow-title", "What should we prototype next?")
            .await;
        assert_eq!(
            s.checked("questionnaire-flow-direction-delegation").await,
            Some(true)
        );
        s.expect_text(
            "questionnaire-nav-current",
            "Current: direction · enabled items: 3 · complete: false",
        )
        .await;
    }

    pub(super) async fn press_b(&mut self) {
        let mut s = QuestionnaireSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Focus("questionnaire-letters-focus")).await);
        s.act(Input::PressKey("right")).await;
        s.expect_text("questionnaire-letters-progress", "Question 1 of 2")
            .await;
        assert!(!s.has_node("questionnaire-letters-error").await);
        assert_eq!(
            s.focused().await.as_deref(),
            Some("questionnaire-letters-focus")
        );

        s.act(Input::PressKey("b")).await;
        s.expect_text("questionnaire-letters-title", "Confirm the keyboard result")
            .await;
        assert!(s.act(Input::Enter("questionnaire-letters-previous")).await);
        assert_eq!(
            s.checked("questionnaire-letters-pick-second").await,
            Some(true)
        );
        assert_eq!(
            s.checked("questionnaire-letters-pick-first").await,
            Some(false)
        );

        assert!(s.act(Input::Focus("questionnaire-letters-freeform")).await);
        s.act(Input::PressKey("enter")).await;
        s.expect_text("questionnaire-letters-progress", "Question 1 of 2")
            .await;
        assert!(
            s.act(Input::TypeText("questionnaire-letters-freeform", "ABC"))
                .await
        );
        assert_eq!(
            s.draft("questionnaire-letters-freeform").await.as_deref(),
            Some("ABC")
        );
        assert!(s.act(Input::Focus("questionnaire-numbers-focus")).await);
        s.act(Input::PressKey("3")).await;
        assert_eq!(
            s.checked("questionnaire-numbers-pick-third").await,
            Some(true)
        );
        assert_eq!(
            s.checked("questionnaire-letters-pick-second").await,
            Some(true)
        );
    }

    pub(super) async fn choose_cloud(&mut self) {
        let mut s = QuestionnaireSteps::new(self.panel);
        s.open().await;
        assert!(
            s.act(Input::Enter("questionnaire-controlled-runtime-local"))
                .await
        );
        s.act(Input::AdvanceMs(150)).await;
        s.expect_text(
            "questionnaire-controlled-title",
            "How should updates be delivered?",
        )
        .await;
        assert!(s.act(Input::Enter("questionnaire-controlled-jump")).await);
        s.expect_text(
            "questionnaire-controlled-title",
            "Where will this workflow run?",
        )
        .await;

        assert!(
            s.act(Input::Enter("questionnaire-controlled-runtime-cloud"))
                .await
        );
        s.act(Input::AdvanceMs(150)).await;
        s.expect_text(
            "questionnaire-controlled-status",
            "Environment enabled: Runtime is Cloud",
        )
        .await;
        s.expect_text("questionnaire-controlled-progress", "Question 2 of 3")
            .await;

        assert!(s.act(Input::Enter("questionnaire-controlled-skip")).await);
        s.expect_text("questionnaire-controlled-title", "Which cloud environment?")
            .await;
        s.expect_text("questionnaire-controlled-previous", "Back")
            .await;
        s.expect_text("questionnaire-controlled-confirm", "Finish")
            .await;
    }

    pub(super) async fn dialog_and_custom_choice(&mut self) {
        let mut s = QuestionnaireSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("questionnaire-dialog-open")).await);
        s.expect_text("questionnaire-dialog-title", "Workspace setup")
            .await;
        s.expect_text(
            "questionnaire-dialog-flow-title",
            "Which workspace should we open?",
        )
        .await;
        assert!(s.act(Input::Enter("questionnaire-dialog-cancel")).await);
        assert!(!s.has_node("questionnaire-dialog").await);

        assert!(
            s.act(Input::Enter("questionnaire-custom-presentation-compact"))
                .await
        );
        assert_eq!(
            s.checked("questionnaire-custom-presentation-compact").await,
            Some(true)
        );
        assert_eq!(
            s.checked("questionnaire-flow-direction-delegation").await,
            Some(true)
        );
    }

    pub(super) async fn read_descriptions(&mut self) {
        let mut s = QuestionnaireSteps::new(self.panel);
        s.open().await;
        s.expect_text(
            "panel-description",
            "Composable multi-step questions with answers, validation, progress, and navigation.",
        )
        .await;
        for (id, heading, description) in [
            (
                "questionnaire-sec-flow",
                "Complete flow",
                "Required single choice, multiple choice, freeform input, skip, disabled item, and submit events.",
            ),
            (
                "questionnaire-sec-validation",
                "Validation and external errors",
                "Next validates the active item; external errors remain host-owned until cleared or fixed.",
            ),
            (
                "questionnaire-sec-nav",
                "Navigation state",
                "The host can inspect current item, answers, status, available actions, and events.",
            ),
            (
                "questionnaire-sec-kbd",
                "Shortcuts and keyboard",
                "The fixture exposes focus, answers, drafts, and events while testing the full keyboard contract.",
            ),
            (
                "questionnaire-sec-controlled",
                "Controlled current, conditional items, and custom actions",
                "The host synchronizes Environment from the Runtime answer; custom actions use NavigationState visibility.",
            ),
            (
                "questionnaire-sec-card-dialog",
                "Card and Dialog composition",
                "GroupBox or Dialog owns the surface and its close behavior; the questionnaire keeps progress, items, and actions together.",
            ),
            (
                "questionnaire-sec-custom",
                "Custom choice composition",
                "Customize indicator, content, shortcut renderers, and style seams while preserving Questionnaire state and behavior.",
            ),
        ] {
            s.expect_text(&format!("{id}-heading"), heading).await;
            s.expect_text(&format!("{id}-description"), description)
                .await;
        }
    }

    pub(super) async fn resize_keeps_tools_and_draft(&mut self) {
        let mut s = QuestionnaireSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("questionnaire-flow-confirm")).await);
        assert!(s.act(Input::Enter("questionnaire-flow-tools-editor")).await);
        let original_summary = s.text("questionnaire-nav-answers").await.unwrap();

        for (choice, label, field_h, badge_s) in [
            (SizeChoice::XSmall, "Size: XSmall", 20.0, 16.0),
            (SizeChoice::Small, "Size: Small", 24.0, 18.0),
            (SizeChoice::Medium, "Size: Medium", 32.0, 20.0),
            (SizeChoice::Large, "Size: Large", 44.0, 24.0),
            (SizeChoice::Medium, "Size: Medium", 32.0, 20.0),
        ] {
            assert!(s.act(Input::OpenSizeMenu).await);
            assert!(s.act(Input::SelectSize(choice)).await);
            assert!(!s.has_node("questionnaire-size-choices").await);
            s.expect_text("questionnaire-size", label).await;
            s.expect_text("questionnaire-nav-answers", &original_summary)
                .await;
            assert_eq!(
                s.checked("questionnaire-flow-tools-editor").await,
                Some(true)
            );
            assert_eq!(
                s.enabled("questionnaire-flow-tools-browser").await,
                Some(false)
            );
            assert_eq!(
                s.draft("questionnaire-flow-freeform").await.as_deref(),
                Some("Terminal")
            );
            let flow_box = s.bounds("questionnaire-flow").await;
            let flow_input = s.bounds("questionnaire-flow-freeform").await;
            let internal_box = s.bounds("questionnaire-internal").await;
            let internal_input = s.bounds("questionnaire-internal-freeform").await;
            assert!(
                (flow_input.width - 448.0).abs() <= 2.0,
                "flow_input width mismatch for {label}: {flow_input:?} (flow={flow_box:?}, internal_input={internal_input:?}, internal={internal_box:?})"
            );
            assert!(
                (internal_input.width - 600.0).abs() <= 2.0,
                "internal_input width mismatch for {label}: {internal_input:?}"
            );
            assert!(
                (flow_input.height - field_h).abs() <= 2.0,
                "flow_input height mismatch for {label}: expected {field_h}, got {flow_input:?}"
            );
            assert!(
                (internal_input.height - field_h).abs() <= 2.0,
                "internal_input height mismatch for {label}: expected {field_h}, got {internal_input:?}"
            );
            let badge = s.bounds("questionnaire-flow-tools-editor-shortcut").await;
            assert!(
                (badge.width - badge_s).abs() <= 2.0,
                "badge width mismatch for {label}: expected {badge_s}, got {badge:?}"
            );
            assert!(
                (badge.height - badge_s).abs() <= 2.0,
                "badge height mismatch for {label}: expected {badge_s}, got {badge:?}"
            );

            assert!(s.act(Input::OpenSizeMenu).await);
            assert!(s.menu_checked(choice).await);
            assert!(s.act(Input::SelectSize(choice)).await);
        }
    }
}
