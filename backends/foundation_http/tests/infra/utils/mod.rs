//! Protocol trait and domain-specific language (DSL) for HTTP middleware
//! acceptance scenarios.

use std::collections::HashMap;

/// Typed observation returned by a protocol driver for one HTTP exchange.
#[derive(Clone, Debug)]
pub struct HttpExchangeObservation {
    pub status: u16,
    pub headers: HashMap<String, Vec<String>>,
    pub body: Vec<u8>,
}

impl HttpExchangeObservation {
    /// Return the first header value matching `name` (case-insensitive).
    #[must_use]
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .get(&name.to_ascii_lowercase())
            .and_then(|vals| vals.first())
            .map(String::as_str)
    }

    /// Return the body decoded as UTF-8 text.
    #[must_use]
    pub fn body_text(&self) -> String {
        String::from_utf8_lossy(&self.body).to_string()
    }
}

/// Domain protocol for driving HTTP middleware and route parameter scenarios.
pub trait HttpMiddlewareProtocol {
    /// Send a request to the configured application and return the observation.
    fn send_request(
        &mut self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &[u8],
    ) -> HttpExchangeObservation;

    /// Return the count of completed responses observed by middleware hooks.
    fn completed_response_count(&self) -> usize;

    /// Return the last recorded response summary status code, if any.
    fn last_completed_status(&self) -> Option<u16>;

    /// Return the last recorded bytes written count, if any.
    fn last_completed_bytes(&self) -> Option<u64>;
}

/// Domain-specific language (DSL) wrapping a protocol driver for acceptance tests.
pub struct MiddlewareDsl<D> {
    driver: D,
    last_response: Option<HttpExchangeObservation>,
}

impl<D: HttpMiddlewareProtocol> MiddlewareDsl<D> {
    /// Create a DSL backed by `driver`.
    #[must_use]
    pub fn new(driver: D) -> Self {
        Self {
            driver,
            last_response: None,
        }
    }

    /// Send a request and store the observation for subsequent assertions.
    pub fn when_client_sends(
        &mut self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &[u8],
    ) {
        let obs = self.driver.send_request(method, path, headers, body);
        self.last_response = Some(obs);
    }

    /// Assert that the response has the expected HTTP status code.
    pub fn then_status_is(&self, expected: u16) {
        let obs = self
            .last_response
            .as_ref()
            .expect("a request must run before asserting status");
        assert_eq!(obs.status, expected, "unexpected HTTP status");
    }

    /// Assert that the response contains a header with the expected value.
    pub fn then_header_is(&self, name: &str, expected: &str) {
        let obs = self
            .last_response
            .as_ref()
            .expect("a request must run before asserting headers");
        assert_eq!(
            obs.header(name),
            Some(expected),
            "unexpected value for header `{name}` (headers: {:?})",
            obs.headers
        );
    }

    /// Assert that a response header contains the expected substring (case-insensitive).
    pub fn then_header_contains(&self, name: &str, token: &str) {
        let obs = self
            .last_response
            .as_ref()
            .expect("a request must run before asserting headers");
        let combined = obs
            .headers
            .get(&name.to_ascii_lowercase())
            .map(|vals| vals.join(", "))
            .unwrap_or_default();
        assert!(
            combined
                .to_ascii_lowercase()
                .contains(&token.to_ascii_lowercase()),
            "header `{name}` value `{combined}` does not contain `{token}`"
        );
    }

    /// Assert that a response header is absent.
    #[allow(dead_code)]
    pub fn then_header_is_absent(&self, name: &str) {
        let obs = self
            .last_response
            .as_ref()
            .expect("a request must run before asserting headers");
        assert!(
            obs.header(name).is_none(),
            "expected header `{name}` to be absent, got {:?}",
            obs.header(name)
        );
    }

    /// Assert that the response body equals the expected UTF-8 text.
    pub fn then_body_text_is(&self, expected: &str) {
        let obs = self
            .last_response
            .as_ref()
            .expect("a request must run before asserting body");
        assert_eq!(obs.body_text(), expected);
    }

    /// Assert that the raw response body decompresses via gzip to `expected`.
    pub fn then_gzip_body_decompresses_to(&self, expected: &str) {
        let obs = self
            .last_response
            .as_ref()
            .expect("a request must run before asserting gzip body");
        let decoded = super::helpers::gunzip_bytes(&obs.body);
        assert_eq!(String::from_utf8_lossy(&decoded), expected);
    }

    /// Assert that the completion hook recorded at least `expected` responses
    /// with the expected final status code.
    pub fn then_completion_hook_recorded(&self, expected_count: usize, expected_status: u16) {
        assert_eq!(
            self.driver.completed_response_count(),
            expected_count,
            "unexpected completion hook count"
        );
        assert_eq!(
            self.driver.last_completed_status(),
            Some(expected_status),
            "unexpected completion hook status"
        );
        assert!(
            self.driver.last_completed_bytes().is_some(),
            "completion hook must report bytes_written"
        );
    }
}
