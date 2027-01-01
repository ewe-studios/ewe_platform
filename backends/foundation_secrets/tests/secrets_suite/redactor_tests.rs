//! Streaming output redactor tests for chunk-split secrets and high-entropy tokens.

#![cfg(not(target_arch = "wasm32"))]

use foundation_secrets::{shannon_entropy, RedactorConfig, StreamingRedactor};

fn stream_in_chunks(redactor: &mut StreamingRedactor, input: &str, chunk_size: usize) -> String {
    let mut output = Vec::new();
    for chunk in input.as_bytes().chunks(chunk_size) {
        output.extend_from_slice(&redactor.push_chunk(chunk));
    }
    output.extend_from_slice(&redactor.finish());
    String::from_utf8(output).expect("valid utf-8 redacted output")
}

#[test]
fn redacts_known_secrets_split_across_three_byte_and_one_byte_chunks() {
    let secret_a = "sk_live_9876543210_secret_alpha";
    let secret_b = "db:pass@word=with/punctuation!42";
    let input = format!("boot ok; token={secret_a} and dsn={secret_b}\nhealthy=true\n");

    for chunk_size in [3usize, 1usize, 7usize] {
        let mut redactor = StreamingRedactor::new(RedactorConfig::default());
        redactor.register_secret(secret_a);
        redactor.register_secret(secret_b);

        let result = stream_in_chunks(&mut redactor, &input, chunk_size);
        assert!(
            !result.contains(secret_a),
            "chunk_size={chunk_size} leaked secret_a: {result}"
        );
        assert!(
            !result.contains(secret_b),
            "chunk_size={chunk_size} leaked secret_b: {result}"
        );
        assert_eq!(
            result,
            "boot ok; token=[REDACTED] and dsn=[REDACTED]\nhealthy=true\n"
        );
    }
}

#[test]
fn redacts_unregistered_high_entropy_tokens_split_across_three_byte_chunks() {
    let random_token = "aB9xK2mP7qR4vW8zL3nC6tY1uE5hJ0dF";
    assert!(shannon_entropy(random_token.as_bytes()) > 4.2);

    let low_entropy = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let normal_word = "foundation_secrets_service_ready";
    let input =
        format!("event=start auth={random_token} repeat={low_entropy} status={normal_word}\n");

    let mut redactor = StreamingRedactor::new(RedactorConfig::default());
    let result = stream_in_chunks(&mut redactor, &input, 3);
    assert!(
        !result.contains(random_token),
        "high-entropy token leaked: {result}"
    );
    assert!(result.contains("auth=[REDACTED]"));
    assert!(result.contains(low_entropy));
    assert!(result.contains(normal_word));
}

#[test]
fn custom_config_bounds_overlap_and_uses_custom_replacement() {
    let config = RedactorConfig::default()
        .with_max_overlap_bytes(64)
        .with_replacement("***");
    let mut redactor = StreamingRedactor::new(config);
    redactor.register_secret("top-secret-value");

    let result = stream_in_chunks(&mut redactor, "msg=top-secret-value done", 3);
    assert_eq!(result, "msg=*** done");
}
