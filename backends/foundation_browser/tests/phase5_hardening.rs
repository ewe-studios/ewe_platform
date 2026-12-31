//! Contract tests for Phase 5 `foundation_browser` guards:
//! auto-dismissing JavaScript dialogs, console error capture, and `check_passwords` screenshot guard.

use std::sync::Mutex;

use foundation_browser::jsonrpc::EventSub;
use foundation_browser::{
    check_password_overlap, handle_javascript_dialog_opening, parse_console_api_error,
    parse_javascript_dialog_event, BrowserError, PasswordFieldOverlap, Rect, Result,
    ScreenshotLimits, WireProtocol,
};
use serde_json::{json, Value};

struct RecordingWire {
    calls: Mutex<Vec<(String, Value, Option<String>)>>,
}

impl RecordingWire {
    fn new() -> Self {
        Self {
            calls: Mutex::new(Vec::new()),
        }
    }

    fn calls(&self) -> Vec<(String, Value, Option<String>)> {
        self.calls.lock().expect("lock").clone()
    }
}

impl WireProtocol for RecordingWire {
    fn call(&self, method: &str, params: Value, session: Option<&str>) -> Result<Value> {
        self.calls.lock().expect("lock").push((
            method.to_owned(),
            params,
            session.map(ToOwned::to_owned),
        ));
        Ok(json!({}))
    }

    fn subscribe(&self, _method: &str) -> EventSub {
        let (_tx, rx) = std::sync::mpsc::channel();
        rx
    }
}

#[test]
fn phase5_javascript_dialog_parser_and_auto_dismiss() {
    let event = json!({
        "type": "alert",
        "message": "Session expired",
        "url": "https://app.test/login",
        "defaultPrompt": ""
    });
    let parsed = parse_javascript_dialog_event(&event).expect("parse dialog event");
    assert_eq!(parsed.dialog_type, "alert");
    assert_eq!(parsed.message, "Session expired");
    assert_eq!(parsed.url, "https://app.test/login");

    let wire = RecordingWire::new();
    let handled = handle_javascript_dialog_opening(&wire, Some("sess-42"), &event, true)
        .expect("auto-dismiss dialog");
    assert_eq!(handled, parsed);

    let calls = wire.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, "Page.handleJavaScriptDialog");
    assert_eq!(calls[0].1["accept"], json!(true));
    assert_eq!(calls[0].2.as_deref(), Some("sess-42"));
}

#[test]
fn phase5_console_api_error_parser_filters_non_errors() {
    let info_event = json!({
        "type": "log",
        "args": [{ "value": "just info" }]
    });
    assert!(parse_console_api_error(&info_event).is_none());

    let error_event = json!({
        "type": "error",
        "args": [
            { "value": "Unhandled failure:" },
            { "description": "TypeError: boom" }
        ],
        "stackTrace": {
            "callFrames": [{
                "url": "https://app.test/app.js",
                "lineNumber": 41
            }]
        }
    });
    let parsed = parse_console_api_error(&error_event).expect("parse console error");
    assert_eq!(parsed.level, "error");
    assert_eq!(parsed.text, "Unhandled failure: TypeError: boom");
    assert_eq!(
        parsed.source_url.as_deref(),
        Some("https://app.test/app.js")
    );
    assert_eq!(parsed.line, Some(42));
}

#[test]
fn phase5_screenshot_check_passwords_guard_rejects_overlapping_password_fields() {
    let defaults = ScreenshotLimits::default();
    assert!(!defaults.check_passwords);
    assert!(defaults.with_check_passwords(true).check_passwords);

    let fields = vec![PasswordFieldOverlap {
        selector: "input#secret-pass".into(),
        bounds: Rect {
            x: 100.0,
            y: 200.0,
            width: 240.0,
            height: 40.0,
        },
    }];

    // Viewport capture (clip = None) overlaps visible password field -> rejected.
    let err = check_password_overlap(None, &fields)
        .expect_err("viewport screenshot must reject visible password field");
    assert!(matches!(err, BrowserError::Protocol { .. }));
    assert!(err.to_string().contains("input#secret-pass"));

    // Disjoint clip does NOT overlap -> allowed.
    let safe_clip = Rect {
        x: 0.0,
        y: 0.0,
        width: 80.0,
        height: 80.0,
    };
    assert!(check_password_overlap(Some(safe_clip), &fields).is_ok());

    // Overlapping clip -> rejected.
    let overlapping_clip = Rect {
        x: 150.0,
        y: 180.0,
        width: 100.0,
        height: 100.0,
    };
    assert!(check_password_overlap(Some(overlapping_clip), &fields).is_err());
}
