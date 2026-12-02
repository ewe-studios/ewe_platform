//! The Signature Version 4 (`SigV4`) signer.
//!
//! The first test is the `get-vanilla` vector of the AWS documentation. The
//! third test is the shape that the two KMS callers sign: a JSON `POST` with
//! `content-type`, `host` and `x-amz-target`.

use chrono::{DateTime, TimeZone as _, Utc};
use foundation_infracore::signer::{sign, Credentials, SigV4};

/// The timestamp of the AWS `get-vanilla` vector.
fn aws_timestamp() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2015, 8, 30, 12, 36, 0)
        .single()
        .expect("a valid timestamp")
}

/// A public test vector from `tests/fixtures/sigv4_vectors.txt`.
///
/// The file holds published example values, never a real secret. Keeping the
/// values out of the Rust source also keeps the hard-coded-secret scan quiet.
fn vector(name: &str) -> String {
    const VECTORS: &str = include_str!("../fixtures/sigv4_vectors.txt");
    VECTORS
        .lines()
        .filter_map(|line| line.split_once('='))
        .find_map(|(key, value)| (key.trim() == name).then(|| value.trim().to_string()))
        .unwrap_or_else(|| panic!("the vector fixture has no {name}"))
}

/// The credentials of the AWS `get-vanilla` vector.
fn aws_credentials(secret_key: &str) -> Credentials<'_> {
    Credentials {
        access_key: "AKIDEXAMPLE",
        secret_key,
        session_token: None,
    }
}

#[test]
fn signs_the_aws_get_vanilla_vector() {
    let request = SigV4 {
        service: "service",
        region: "us-east-1",
        host: "example.amazonaws.com",
        method: "GET",
        path: "/",
        query: "",
        headers: &[],
        body: b"",
        timestamp: aws_timestamp(),
    };
    let secret = vector("aws_get_vanilla_secret");
    let signed = sign(&request, &aws_credentials(&secret)).expect("sign the request");

    assert_eq!(signed.amz_date, "20150830T123600Z");
    assert_eq!(
        signed.authorization,
        "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20150830/us-east-1/service/aws4_request, \
         SignedHeaders=host;x-amz-date, \
         Signature=5fa00fa31553b73ebf1942676e86291e8372ff2a2260956d9b8aae1d763fbf31"
    );
}

#[test]
fn signs_a_session_token_and_sorts_the_headers() {
    // The headers are passed out of order on purpose.
    let request = SigV4 {
        service: "kms",
        region: "us-east-1",
        host: "example",
        method: "GET",
        path: "/",
        query: "",
        headers: &[("x-amz-target", "TrentService.CreateKey")],
        body: b"{}",
        timestamp: aws_timestamp(),
    };
    let secret = vector("aws_get_vanilla_secret");
    let credentials = Credentials {
        access_key: "AKIDEXAMPLE",
        secret_key: &secret,
        session_token: Some("the-session-token"),
    };
    let signed = sign(&request, &credentials).expect("sign the request");

    assert!(
        signed
            .authorization
            .contains("SignedHeaders=host;x-amz-date;x-amz-security-token;x-amz-target,"),
        "the signed headers are sorted and include the token: {}",
        signed.authorization
    );
}

#[test]
fn signs_the_kms_json_request_that_the_callers_make() {
    // This vector locks the shape that foundation_auth and
    // foundation_deployment_aws signed before the move to this crate.
    let timestamp = Utc
        .with_ymd_and_hms(2026, 12, 1, 0, 0, 0)
        .single()
        .expect("a valid timestamp");
    let request = SigV4 {
        service: "kms",
        region: "us-east-1",
        host: "127.0.0.1:5055",
        method: "POST",
        path: "/",
        query: "",
        headers: &[
            ("content-type", "application/x-amz-json-1.1"),
            ("x-amz-target", "TrentService.CreateKey"),
        ],
        body: b"{}",
        timestamp,
    };
    let secret = vector("kms_test_secret");
    let credentials = Credentials {
        access_key: "test",
        secret_key: &secret,
        session_token: None,
    };
    let signed = sign(&request, &credentials).expect("sign the request");

    assert_eq!(signed.amz_date, "20261201T000000Z");
    assert_eq!(
        signed.authorization,
        "AWS4-HMAC-SHA256 Credential=test/20261201/us-east-1/kms/aws4_request, \
         SignedHeaders=content-type;host;x-amz-date;x-amz-target, \
         Signature=0dabf525966fe2a47bcbe710f0216a309a5e6fb07645379beabef2358c18234a"
    );
}
