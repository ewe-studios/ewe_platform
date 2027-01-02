// Consolidated test module for `tests/backends/foundation_core/units/simple_http`.
//
// This file re-exports all per-module test files so the integration-test binary
// for this directory includes every unit test in a single crate. The list
// mirrors the files created during the non-destructive migration.
//
// If you add new unit test files into this directory, add a corresponding
// `mod` entry here so the test runner picks them up.

#![allow(dead_code)]
#![allow(unused_imports)]
#![allow(unused_variables)]
#![allow(unused_mut)]

mod actions_tests;
mod async_body_readiness_tests;
mod async_body_would_block_tests;
mod blocking_body_read_timeout_tests;
mod body_bytes_wait_tests;
mod body_memory_bound_tests;
mod body_reader_tests;
mod caller_state_propagation_tests;
mod chunked_data_limit_iterator_tests;
mod chunked_encoding;
mod chunked_request_framing_tests;
mod chunked_tests;
mod client_classifier_tests;
mod client_tests;
mod compliance_tests;
mod compression_tests;
mod connection_tests;
mod cookie_tests;
mod data_bytes_tests;
mod dns_async_tests;
mod dns_tests;
mod eof_handling_tests;
mod error_body_close_tests;
mod errors_tests;
mod expect_continue_timeout_tests;
mod f51_unified_client_tests;
mod framing_tests;
mod gzip_response_tests;
mod header_lowercase_tests;
mod http11_response_parts_tests;
mod http_exchange_task_tests;
mod http_redirect_edge_cases_tests;
mod http_redirect_integration;
mod http_redirect_limit_tests;
mod https_body_split_tests;
mod impls_chunk_parser_tests;
mod impls_line_feed_tests;
mod impls_service_action_tests;
mod impls_simple_incoming_tests;
mod impls_simple_url_tests;
mod intro_tests;
mod latency_tracker_tests;
mod nonblocking_client_tests;
mod nonblocking_tests;
mod pool_drain_tests;
mod pool_tests;
mod proxy_tests;
mod pushable_body_tests;
mod redacted_headers_tests;
mod redirects_tests;
mod request_intro_tests;
mod request_tests;
mod response_head_parking_tests;
mod response_reader_tests;
mod simple_http_client_tests;
mod state_tests;
mod timeout_calculator_tests;
mod timeout_tests;
mod tls_task_tests;
mod tls_tests;
mod transfer_encoding_case_tests;
mod try_clone_tests;
mod unix_socket_tests;
mod unsolicited_interim_tests;
mod url_authority_tests;
mod url_mod_tests;
mod url_path_tests;
mod url_query_tests;
mod url_scheme_tests;
mod url_tests;
mod url_trace_tests;

mod wire_serde_tests;
