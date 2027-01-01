//! Domain-specific language (DSL) for Story 04 acceptance scenarios.

use foundation_cloudflare_ext::hibernation::{ConnectWsAttachment, HibernationError};
use foundation_cloudflare_ext::signalr::SignalrAttachment;

use super::drivers::{CloudflareExtProtocol, D1HttpObservation};

#[derive(Debug)]
enum EdgeReplyObservation {
    NotRun,
    Observed(Option<String>),
}

/// Scenario DSL over any [`CloudflareExtProtocol`] driver.
pub struct CloudflareExtDsl<D: CloudflareExtProtocol> {
    driver: D,
    last_ws_result: Option<Result<(), HibernationError>>,
    last_connect_read: Option<Result<Option<ConnectWsAttachment>, HibernationError>>,
    last_signalr_read: Option<Result<Option<SignalrAttachment>, HibernationError>>,
    last_edge_reply: EdgeReplyObservation,
    last_d1: Option<D1HttpObservation>,
}

impl<D: CloudflareExtProtocol> CloudflareExtDsl<D> {
    /// Wrap a protocol driver in the acceptance DSL.
    #[must_use]
    pub fn new(driver: D) -> Self {
        Self {
            driver,
            last_ws_result: None,
            last_connect_read: None,
            last_signalr_read: None,
            last_edge_reply: EdgeReplyObservation::NotRun,
            last_d1: None,
        }
    }

    pub fn given_max_attachment_bytes(&mut self, max_bytes: usize) {
        self.driver.configure_max_attachment_bytes(max_bytes);
    }

    pub fn given_accepted_connect_socket(
        &mut self,
        tags: &[&str],
        attachment: &ConnectWsAttachment,
    ) {
        self.driver
            .accept_connect_socket(tags, attachment)
            .expect("initial socket accept succeeds");
    }

    pub fn given_corrupt_socket_attachment(&mut self, raw_bytes: &[u8]) {
        self.driver.corrupt_active_socket_attachment(raw_bytes);
    }

    pub fn given_d1_binding_absent(&mut self) {
        self.driver.set_d1_binding_present(false);
    }

    pub fn when_accepting_connect_socket(
        &mut self,
        tags: &[&str],
        attachment: &ConnectWsAttachment,
    ) {
        self.last_ws_result = Some(self.driver.accept_connect_socket(tags, attachment));
    }

    pub fn when_saving_connect_attachment(&mut self, attachment: &ConnectWsAttachment) {
        self.last_ws_result = Some(self.driver.save_connect_attachment(attachment));
    }

    pub fn when_waking_and_reading_attachment(&mut self) {
        self.last_connect_read = Some(self.driver.wake_and_read_connect_attachment());
    }

    pub fn when_configuring_auto_response(&mut self, request: &str, response: &str) {
        self.last_ws_result = Some(self.driver.set_auto_response(request, response));
    }

    pub fn when_receiving_edge_frame(&mut self, frame: &str) {
        self.last_edge_reply =
            EdgeReplyObservation::Observed(self.driver.simulate_edge_frame(frame));
    }

    pub fn when_roundtripping_signalr_attachment(&mut self, attachment: &SignalrAttachment) {
        self.last_signalr_read = Some(self.driver.roundtrip_signalr_attachment(attachment));
    }

    pub fn when_sending_d1_request(
        &mut self,
        incoming_bookmark: Option<&str>,
        statements: &[&str],
    ) {
        let owned: Vec<String> = statements.iter().map(|s| (*s).to_string()).collect();
        self.last_d1 = Some(self.driver.send_d1_request(incoming_bookmark, &owned));
    }

    pub fn then_connect_attachment_equals(&self, expected: &ConnectWsAttachment) {
        let actual = self
            .last_connect_read
            .as_ref()
            .expect("wake read was called")
            .as_ref()
            .expect("wake read succeeded")
            .as_ref()
            .expect("attachment present");
        assert_eq!(actual, expected);
    }

    pub fn then_attachment_rejected_as_too_large(&self, expected_max: usize) {
        let err = self
            .last_ws_result
            .as_ref()
            .expect("ws write was called")
            .as_ref()
            .expect_err("expected AttachmentTooLarge error");
        match err {
            HibernationError::AttachmentTooLarge { bytes, max_bytes } => {
                assert!(*bytes > *max_bytes);
                assert_eq!(*max_bytes, expected_max);
            }
            other => panic!("expected AttachmentTooLarge, got: {other:?}"),
        }
    }

    pub fn then_attachment_decode_failed(&self) {
        let err = self
            .last_connect_read
            .as_ref()
            .expect("wake read was called")
            .as_ref()
            .expect_err("expected AttachmentDecode error");
        assert!(
            matches!(err, HibernationError::AttachmentDecode(_)),
            "expected AttachmentDecode, got: {err:?}"
        );
    }

    pub fn then_auto_response_recorded(&self, expected_req: &str, expected_resp: &str) {
        self.last_ws_result
            .as_ref()
            .expect("auto-response was configured")
            .as_ref()
            .expect("set_auto_response succeeded");
        assert_eq!(
            self.driver.recorded_auto_response(),
            Some((expected_req.to_string(), expected_resp.to_string()))
        );
    }

    pub fn then_edge_reply_is(&self, expected: Option<&str>) {
        match &self.last_edge_reply {
            EdgeReplyObservation::Observed(actual) => assert_eq!(actual.as_deref(), expected),
            EdgeReplyObservation::NotRun => panic!("edge frame was not sent"),
        }
    }

    pub fn then_signalr_attachment_equals(&self, expected: &SignalrAttachment) {
        let actual = self
            .last_signalr_read
            .as_ref()
            .expect("signalr roundtrip ran")
            .as_ref()
            .expect("signalr roundtrip succeeded")
            .as_ref()
            .expect("signalr attachment present");
        assert_eq!(actual, expected);
    }

    pub fn then_d1_session_active(&self) {
        let obs = self.last_d1.as_ref().expect("d1 request ran");
        assert!(obs.has_active_session, "expected active D1 session in Ctx");
    }

    pub fn then_d1_session_absent(&self) {
        let obs = self.last_d1.as_ref().expect("d1 request ran");
        assert!(!obs.has_active_session, "expected no D1 session in Ctx");
    }

    pub fn then_d1_opened_with(&self, expected: &str) {
        let obs = self.last_d1.as_ref().expect("d1 request ran");
        assert_eq!(obs.opened_constraint.as_deref(), Some(expected));
    }

    pub fn then_response_bookmark_present(&self) -> String {
        let obs = self.last_d1.as_ref().expect("d1 request ran");
        obs.response_bookmark_header
            .clone()
            .expect("expected bookmark header in response")
    }

    pub fn then_response_bookmark_absent(&self) {
        let obs = self.last_d1.as_ref().expect("d1 request ran");
        assert!(
            obs.response_bookmark_header.is_none(),
            "expected no bookmark header, got {:?}",
            obs.response_bookmark_header
        );
    }

    pub fn then_batch_committed(&self, expected_count: usize) {
        let obs = self.last_d1.as_ref().expect("d1 request ran");
        let res = obs
            .batch_result
            .as_ref()
            .expect("batch ran")
            .as_ref()
            .expect("batch succeeded");
        assert_eq!(res.statements_run, expected_count);
        assert!(res.bookmark.is_some());
        assert_eq!(obs.committed_statements.len(), expected_count);
    }

    pub fn then_batch_failed_and_rolled_back(&self) {
        let obs = self.last_d1.as_ref().expect("d1 request ran");
        let err = obs
            .batch_result
            .as_ref()
            .expect("batch ran")
            .as_ref()
            .expect_err("expected batch error");
        assert!(err.to_string().contains("statement failed"));
        assert!(
            obs.committed_statements.is_empty(),
            "expected zero committed statements after rollback, got {:?}",
            obs.committed_statements
        );
    }
}
