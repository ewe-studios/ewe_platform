//! Check the measured conversation row on the simulated desktop.
use crate::{
    simulated_message_samples::{open, read_earlier_notes},
    type_into,
};
use foundation_core::valtron::valtron_test;

#[valtron_test]
async fn streaming_keeps_the_top_of_earlier_note_six_after_returning_from_message() {
    const EARLIER_NOTE: &str = "message-scroller-earlier-6";

    for server in [false, true] {
        let mut host = open(server).await;
        assert!(host.enter_named("Message"));
        type_into(&mut host, "message-sample-draft", "sample");
        let draft = host
            .draft_value("message-sample-draft")
            .expect("Read the edited reply draft");
        assert!(draft.ends_with("sample"));
        assert!(host.enter_named("message-retry-file"));
        assert_eq!(
            host.draft_value("message-sample-draft").as_deref(),
            Some(draft.as_str())
        );

        assert!(host.enter_named("panel-back"));
        assert!(host.enter_named("MessageScroller"));
        read_earlier_notes(&mut host);

        let before = host
            .named_bounds(EARLIER_NOTE)
            .expect("Measure the reading row");

        assert!(host.enter_named("message-scroller-start"));
        assert_eq!(
            host.named_text("message-scroller-reply").as_deref(),
            Some("The sample response")
        );
        assert_eq!(
            host.named_bounds(EARLIER_NOTE).map(|row| row.top()),
            Some(before.top()),
            "Opening chunk, server = {server}"
        );

        assert!(host.enter_named("message-scroller-continue"));
        assert_eq!(
            host.named_text("message-scroller-reply").as_deref(),
            Some("The sample response is ready.")
        );
        assert_eq!(
            host.named_bounds(EARLIER_NOTE).map(|row| row.top()),
            Some(before.top()),
            "Next chunk, server = {server}"
        );
    }
}
