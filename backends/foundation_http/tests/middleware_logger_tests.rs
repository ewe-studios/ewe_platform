//! Logger middleware tests (moved from `src/shared/middleware/logger.rs`).

use foundation_http::shared::middleware::{LogLevel, LoggerConfig, LoggerMiddleware};

#[test]
fn test_logger_config_default() {
    let config = LoggerConfig::default();
    assert_eq!(config.level, LogLevel::Info);
    assert!(config.include_client_ip);
    assert!(!config.include_headers);
    assert!(config.include_query);
    assert!(config.log_response_time);
}

#[test]
fn test_logger_middleware_info() {
    let mw = LoggerMiddleware::info();
    assert_eq!(mw.level(), LogLevel::Info);
}

#[test]
fn test_logger_middleware_debug() {
    let mw = LoggerMiddleware::debug();
    assert_eq!(mw.level(), LogLevel::Debug);
}

#[tracing_test::traced_test]
#[test]
fn logger_includes_query_only_in_its_enabled_field() {
    use foundation_core::valtron::block_on_future_scoped;
    use foundation_http::shared::context::Ctx;
    use foundation_http::shared::middleware::HttpMiddleware;
    use foundation_http::{SimpleIncomingRequest, SimpleMethod};

    // A token stands in for a secret. It must never reach the logger's own
    // lines while query logging is off, and it must appear only in the query
    // field when on.
    const SECRET: &str = "synthetic-logger-secret";
    // The request builder traces the raw target at TRACE (separate leak,
    // issue #1390). This test claims only the lines this middleware writes.
    const LOGGER: &str = "foundation_http::shared::middleware::logger:";

    let middleware = LoggerMiddleware::new(LoggerConfig {
        include_query: false,
        ..LoggerConfig::default()
    });
    let mut request = SimpleIncomingRequest::builder()
        .with_parsed_url(format!("/example?token={SECRET}"))
        .with_method(SimpleMethod::GET)
        .build()
        .expect("valid request");
    let ctx = Ctx::host();
    let _ = block_on_future_scoped(middleware.on_request(&ctx, &mut request));

    logs_assert(|lines| {
        let logger_lines: Vec<&str> = lines
            .iter()
            .copied()
            .filter(|line| line.contains(LOGGER))
            .collect();
        if logger_lines.is_empty() {
            return Err("the logger middleware wrote nothing".to_string());
        }
        if !logger_lines
            .iter()
            .any(|line| line.contains("GET /example"))
        {
            return Err(format!(
                "the method and path line is missing: {logger_lines:?}"
            ));
        }
        for line in &logger_lines {
            if line.contains("GET /example?token=") {
                return Err(format!(
                    "the method and path line carries the query: {line}"
                ));
            }
            if line.contains(SECRET) || line.contains("query=?") {
                return Err(format!("the disabled query reached the log: {line}"));
            }
        }
        Ok(())
    });

    let _ = block_on_future_scoped(LoggerMiddleware::defaults().on_request(&ctx, &mut request));

    logs_assert(|lines| {
        let logger_lines: Vec<&str> = lines
            .iter()
            .copied()
            .filter(|line| line.contains(LOGGER))
            .collect();
        if !logger_lines
            .iter()
            .any(|line| line.contains(&format!("query=?token={SECRET}")))
        {
            return Err(format!(
                "the enabled query field is missing: {logger_lines:?}"
            ));
        }
        if logger_lines
            .iter()
            .any(|line| line.contains("GET /example?token="))
        {
            return Err("the method and path line carries the query".to_string());
        }
        Ok(())
    });
}
