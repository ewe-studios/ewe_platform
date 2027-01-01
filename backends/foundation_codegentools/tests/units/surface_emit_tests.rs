//! Unit tests for `foundation_codegentools::surface_emit`.

use foundation_codegen::scan_source;
use foundation_codegentools::surface_emit::{
    emit_javascript_client, emit_openapi, emit_rust_client, emit_typescript_client,
    write_emitted_files, JsClientConfig, OpenApiInfo, OpenApiVersion, RustClientConfig,
    SurfaceEmitError, TsClientConfig,
};
use swc_common::{sync::Lrc, FileName, SourceMap};
use swc_ecma_ast::EsVersion;
use swc_ecma_parser::{lexer::Lexer, EsSyntax, Parser, StringInput, Syntax};

fn assert_pure_es2022(name: &str, code: &str) {
    let cm: Lrc<SourceMap> = Lrc::default();
    let fm = cm.new_source_file(
        Lrc::new(FileName::Custom(name.to_string())),
        code.to_string(),
    );
    let lexer = Lexer::new(
        Syntax::Es(EsSyntax::default()),
        EsVersion::Es2022,
        StringInput::from(&*fm),
        None,
    );
    let mut parser = Parser::new_from(lexer);
    parser
        .parse_module()
        .unwrap_or_else(|err| panic!("{name} failed ES2022 parse: {:?}", err.kind()));
    let errs = parser.take_errors();
    assert!(errs.is_empty(), "{name} had ES2022 parse errors: {errs:?}");
}

#[test]
fn all_emitters_reject_invalid_ir_before_emitting() {
    let invalid = scan_source(
        r#"
        #[foundation_http::get("/missing", openapi = { response = DoesNotExist })]
        pub async fn get_missing() -> DoesNotExist { unimplemented!() }
        "#,
    )
    .expect("scan");

    assert!(matches!(
        emit_openapi(&invalid, OpenApiVersion::V3_1, &OpenApiInfo::new("T", "1.0")),
        Err(SurfaceEmitError::InvalidIr(_))
    ));
    assert!(matches!(
        emit_typescript_client(&invalid, &TsClientConfig::default()),
        Err(SurfaceEmitError::InvalidIr(_))
    ));
    assert!(matches!(
        emit_javascript_client(&invalid, &JsClientConfig::default()),
        Err(SurfaceEmitError::InvalidIr(_))
    ));
    assert!(matches!(
        emit_rust_client(&invalid, &RustClientConfig::default()),
        Err(SurfaceEmitError::InvalidIr(_))
    ));
}

#[test]
fn ts_and_js_emitters_have_method_parity_and_valid_es2022_for_complex_schemas() {
    let source = r#"
        #[derive(JsonSchema)]
        pub struct FilterQuery {
            pub limit: Option<u32>,
        }

        #[derive(JsonSchema)]
        pub struct ComplexPayload {
            pub items: Vec<String>,
            pub labels: std::collections::BTreeMap<String, i64>,
            pub r#type: String,
        }

        #[derive(JsonSchema)]
        pub enum EventKind {
            Created { id: String },
            Deleted,
        }

        #[foundation_http::post("/records/{record_id}", openapi = { request = ComplexPayload, response = EventKind })]
        pub async fn update_record(record_id: String, q: Query<FilterQuery>, body: Json<ComplexPayload>) -> EventKind {
            unimplemented!()
        }
    "#;
    let ir = scan_source(source).expect("scan");

    let ts = emit_typescript_client(&ir, &TsClientConfig::new("RecordsClient")).expect("ts");
    let js = emit_javascript_client(&ir, &JsClientConfig::new("RecordsClient")).expect("js");
    let rs = emit_rust_client(&ir, &RustClientConfig::new("RecordsClient")).expect("rs");

    assert!(ts["http-client.ts"].contains("async updateRecord("));
    assert!(js["http-client.js"].contains("async updateRecord("));
    assert!(ts["http-client.ts"].contains("URLSearchParams"));
    assert!(js["http-client.js"].contains("URLSearchParams"));

    for (name, code) in &js {
        assert_pure_es2022(name, code);
    }
    for (name, code) in &rs {
        syn::parse_file(code).unwrap_or_else(|e| panic!("{name} failed syn parse: {e}"));
    }

    let tmp = tempfile::TempDir::new().expect("tempdir");
    let written = write_emitted_files(tmp.path(), &js).expect("write files");
    assert_eq!(written, js.len());
    assert!(tmp.path().join("http-client.js").is_file());
}
