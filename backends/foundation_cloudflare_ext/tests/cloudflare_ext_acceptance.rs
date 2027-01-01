//! Executable acceptance specification entry point for Story 04.

#![cfg(all(feature = "hibernation", feature = "d1-sessions", feature = "signalr"))]

mod acceptance;
mod infra;

#[test]
fn hub_serializes_and_restores_typed_socket_attachment_on_wake() {
    acceptance::scenario_hub_serializes_and_restores_typed_socket_attachment_on_wake();
}

#[test]
fn hub_rejects_an_attachment_that_exceeds_the_configured_byte_limit() {
    acceptance::scenario_hub_rejects_oversized_attachment_and_keeps_previous();
}

#[test]
fn hub_reports_a_typed_error_on_corrupt_attachment_bytes() {
    acceptance::scenario_hub_reports_typed_error_on_corrupt_attachment_bytes();
}

#[test]
fn hub_configures_auto_response_request_and_response_pair() {
    acceptance::scenario_hub_configures_auto_response_pair();
}

#[test]
fn connect_ws_attachment_survives_hibernation_round_trip() {
    acceptance::scenario_connect_ws_attachment_survives_hibernation_round_trip();
}

#[test]
fn signalr_attachment_survives_hibernation_round_trip() {
    acceptance::scenario_signalr_attachment_survives_hibernation();
}

#[test]
fn first_write_without_a_bookmark_returns_a_new_session_bookmark_header() {
    acceptance::scenario_first_write_without_bookmark_returns_new_session_bookmark();
}

#[test]
fn follow_up_request_resumes_the_d1_session_from_the_supplied_bookmark() {
    acceptance::scenario_follow_up_request_resumes_d1_session_from_bookmark();
}

#[test]
fn d1_session_middleware_passes_through_when_no_d1_binding_exists() {
    acceptance::scenario_d1_middleware_passes_through_without_binding();
}

#[test]
fn session_batch_executes_all_statements_and_advances_the_bookmark() {
    acceptance::scenario_session_batch_executes_statements_and_advances_bookmark();
}

#[test]
fn failed_statement_in_a_batch_rolls_back_the_entire_batch() {
    acceptance::scenario_failed_statement_in_batch_rolls_back_entire_batch();
}

#[test]
fn d1_session_middleware_propagates_bookmark_end_to_end_on_http_app() {
    acceptance::scenario_d1_session_middleware_end_to_end_on_http_app();
}
