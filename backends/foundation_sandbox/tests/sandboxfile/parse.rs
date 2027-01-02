//! The grammar rows of feature 14, section 7: I1, I2 and the syntax table.

use foundation_sandbox::native::images::sandboxfile::{
    BaseRef, Sandboxfile, Step, StepKind, WorkerBase,
};
use foundation_sandbox::shared::error::SandboxError;
use foundation_sandbox::shared::spec::{ImageRef, NetworkMode};
use proptest::prelude::*;

/// The reason of a failed parse.
fn reason(text: &str) -> String {
    match Sandboxfile::parse(text) {
        Ok(file) => panic!("the text parses: {file:?}"),
        Err(error) => match error.current_context() {
            SandboxError::InvalidSpec { field, reason } => {
                assert_eq!(field, "sandboxfile");
                reason.clone()
            }
            other => panic!("the error is not InvalidSpec: {other:?}"),
        },
    }
}

// WHY: A Worker recipe selects one exact build tool version.
// WHAT: Both selectors retain their kind and pin in the canonical recipe.
#[test]
fn parses_and_prints_both_worker_build_selectors() {
    for (selector, expected) in [
        ("ewe/Cloudflare:0.2.5", WorkerBase::Ewe("0.2.5".to_string())),
        (
            "Cloudflare/wrangler:4.170.0",
            WorkerBase::Wrangler("4.170.0".to_string()),
        ),
    ] {
        let source = format!("FROM {selector}\nADD src ./src\n");
        let recipe = Sandboxfile::parse(&source).expect("parse the Worker recipe");
        assert_eq!(
            recipe.steps[0].kind,
            StepKind::From(BaseRef::Worker(expected))
        );
        assert_eq!(recipe.print(), source);
    }
    assert_eq!(
        reason("FROM Cloudflare/wrangler:latest"),
        "line 1: the Worker tool needs an exact major.minor.patch version"
    );
}

#[test]
fn parse_table() {
    // FROM: each source form.
    for (text, base) in [
        ("FROM alpine:3.22\n", BaseRef::Alpine("3.22".to_string())),
        (
            "FROM image:app\n",
            BaseRef::Image(ImageRef::Tag("app".to_string())),
        ),
        (
            "FROM docker:python:3.12-slim\n",
            BaseRef::Docker("python:3.12-slim".to_string()),
        ),
        (
            "FROM tar:/images/root.tar\n",
            BaseRef::Tar("/images/root.tar".into()),
        ),
        (
            "FROM oci:example.com/app:1\n",
            BaseRef::Oci("example.com/app:1".to_string()),
        ),
    ] {
        let file = Sandboxfile::parse(text).expect("the FROM line parses");
        assert_eq!(file.steps[0].kind, StepKind::From(base));
    }
    // A registry source with no reference or a bad one names the line.
    assert!(reason("FROM oci:\n").contains("empty"));
    assert!(reason("FROM oci:not a reference\n").contains("registry reference"));

    // The instruction word is not case sensitive.
    let file = Sandboxfile::parse("from alpine:3.22\nworkdir /opt\n").expect("lower case parses");
    assert!(matches!(file.steps[1].kind, StepKind::Workdir(_)));

    // KERNEL: one name.
    let file = Sandboxfile::parse("FROM alpine:3.22\nKERNEL default\n").expect("KERNEL parses");
    assert_eq!(file.steps[1].kind, StepKind::Kernel("default".to_string()));
    assert!(reason("FROM alpine:3.22\nKERNEL a b\n").contains("one name"));

    // ENV: the value is the rest of the line, and quotes are removed.
    let file =
        Sandboxfile::parse("FROM alpine:3.22\nENV A=x=y\nENV B=\" two \"\n").expect("ENV parses");
    assert_eq!(
        file.steps[1].kind,
        StepKind::Env {
            key: "A".to_string(),
            value: "x=y".to_string()
        }
    );
    assert_eq!(
        file.steps[2].kind,
        StepKind::Env {
            key: "B".to_string(),
            value: " two ".to_string()
        }
    );
    assert!(reason("FROM alpine:3.22\nENV NOVALUE\n").contains("KEY=value"));

    // WORKDIR: absolute.
    assert!(reason("FROM alpine:3.22\nWORKDIR relative\n").contains("not absolute"));

    // USER: one word.
    assert!(reason("FROM alpine:3.22\nUSER two words\n").contains("one user"));

    // ADD: a source and an absolute destination, and an optional octal mode.
    let file = Sandboxfile::parse("FROM alpine:3.22\nADD --mode 0755 ./tool /bin/tool\n")
        .expect("ADD parses");
    assert_eq!(
        file.steps[1].kind,
        StepKind::Add {
            source: "./tool".to_string(),
            destination: "/bin/tool".to_string(),
            mode: Some(0o755)
        }
    );
    let error = reason("FROM alpine:3.22\nADD onlyone\n");
    assert_eq!(error, "line 2: ADD needs a source and a destination");
    assert!(reason("FROM alpine:3.22\nADD ./x relative\n").contains("not absolute"));
    assert!(reason("FROM alpine:3.22\nADD /abs /x\n").contains("relative"));

    // FETCH: the URL, the hash and AS.
    let hash = "9f2c".repeat(16);
    let text = format!("FROM alpine:3.22\nFETCH https://example.com/t sha256:{hash} AS /t\n");
    let file = Sandboxfile::parse(&text).expect("FETCH parses");
    assert!(matches!(file.steps[1].kind, StepKind::Fetch { .. }));
    assert!(reason("FROM alpine:3.22\nFETCH ftp://x a AS /x\n").contains("http://"));
    assert!(
        reason("FROM alpine:3.22\nFETCH https://x sha256:00 AS /x\n").contains("64 hexadecimal")
    );

    // RUN: the default shell, the network mode and a here-document.
    let file = Sandboxfile::parse("FROM alpine:3.22\nRUN echo hi\n").expect("RUN parses");
    let StepKind::Run {
        shell,
        network,
        script,
    } = &file.steps[1].kind
    else {
        panic!("the step is not RUN");
    };
    assert_eq!(shell, &["/bin/sh", "-e", "-s"]);
    assert_eq!(*network, NetworkMode::None);
    assert_eq!(script, "echo hi");

    let text = "FROM alpine:3.22\nRUN --shell \"python3 -\" --network host <<EOF\nprint(1)\nEOF\n";
    let file = Sandboxfile::parse(text).expect("the here-document parses");
    assert_eq!(
        file.steps[1].kind,
        StepKind::Run {
            shell: vec!["python3".to_string(), "-".to_string()],
            network: NetworkMode::Host,
            script: "print(1)\n".to_string(),
        }
    );
    assert!(reason("FROM alpine:3.22\nRUN --network wan echo\n").contains("none or host"));
    assert!(reason("FROM alpine:3.22\nRUN <<EOF\nx\n").contains("not ended"));
}

// WHY: The project needs to declare which service port the target can publish.
// WHAT: The recipe keeps a valid TCP port and rejects invalid values.
#[test]
fn parses_the_service_port() {
    let file =
        Sandboxfile::parse("FROM alpine:3.22\nEXPOSE 8080/tcp\n").expect("the service port parses");
    assert_eq!(
        file.steps[1].kind,
        StepKind::Expose(std::num::NonZeroU16::new(8080).unwrap())
    );
    assert_eq!(file.print(), "FROM alpine:3.22\nEXPOSE 8080\n");
    for port in ["0", "65536", "8080/udp", "8080 9000"] {
        assert!(reason(&format!("FROM alpine:3.22\nEXPOSE {port}\n")).contains("one TCP port"));
    }
}

#[test]
fn parse_rules() {
    // CMD: a JSON array of strings.
    let file = Sandboxfile::parse("FROM alpine:3.22\nCMD [\"sh\", \"-c\", \"echo ok\"]\n")
        .expect("CMD parses");
    assert_eq!(
        file.steps[1].kind,
        StepKind::Cmd(vec![
            "sh".to_string(),
            "-c".to_string(),
            "echo ok".to_string()
        ])
    );
    assert!(reason("FROM alpine:3.22\nCMD onlyone\n").contains("JSON array"));

    // The line continuation joins the next physical line.
    let file = Sandboxfile::parse("FROM alpine:3.22\nRUN echo one \\\nand two\n")
        .expect("the continuation parses");
    assert_eq!(
        file.steps[1].kind,
        StepKind::Run {
            shell: vec!["/bin/sh".to_string(), "-e".to_string(), "-s".to_string()],
            network: NetworkMode::None,
            script: "echo one and two".to_string()
        }
    );
    assert_eq!(file.steps[1].line, 2);

    // A comment and an empty line are ignored.
    let file = Sandboxfile::parse("# a comment\n\nFROM alpine:3.22\n  # another\n")
        .expect("the comments are ignored");
    assert_eq!(file.steps.len(), 1);
    assert_eq!(file.steps[0].line, 3);

    // The first instruction is FROM, and FROM, CMD and KERNEL appear once.
    assert!(reason("RUN echo x\n").contains("must be FROM"));
    assert!(reason("").contains("must be FROM"));
    assert!(reason("FROM alpine:3.22\nFROM alpine:3.23\n").contains("more than one FROM"));
    assert!(reason("FROM alpine:3.22\nCMD [\"a\"]\nCMD [\"b\"]\n").contains("more than one CMD"));
    assert!(reason("FROM alpine:3.22\nKERNEL a\nKERNEL b\n").contains("more than one KERNEL"));

    // An unknown instruction names its line.
    let error = reason("FROM alpine:3.22\nCOPY a b\n");
    assert_eq!(error, "line 2: unknown instruction COPY");
}

proptest! {
    #![proptest_config(crate::control::support::property_config(0x14_01))]

    /// Invariant I1: any valid UTF-8 text gives a result, and the parser never
    /// panics.
    #[test]
    fn parse_never_panics(text in any::<String>()) {
        let _ = Sandboxfile::parse(&text);
    }

    /// Invariant I2: the canonical form parses to the same steps.
    #[test]
    fn parse_print_roundtrip(file in file_strategy()) {
        let printed = file.print();
        let parsed = Sandboxfile::parse(&printed)
            .unwrap_or_else(|error| panic!("the canonical form does not parse: {error}\n{printed}"));
        prop_assert_eq!(parsed, file);
    }
}

/// A step strategy of a file whose printed form is one physical line per step.
fn file_strategy() -> impl Strategy<Value = Sandboxfile> {
    let from = (word_strategy(1, 8), 0_u8..6).prop_map(|(value, choice)| {
        let base = match choice {
            0 => BaseRef::Alpine(value),
            1 => BaseRef::Image(ImageRef::Tag(format!("t{value}"))),
            2 => BaseRef::Image(ImageRef::Key(format!(
                "{:032x}",
                0xabc_u128 + value.len() as u128
            ))),
            3 => BaseRef::Docker(value),
            4 => BaseRef::Oci("example.com/app:1".to_string()),
            _ => BaseRef::Tar(format!("/images/{value}.tar").into()),
        };
        StepKind::From(base)
    });
    let body = prop_oneof![
        (word_strategy(1, 6), value_strategy(0, 8))
            .prop_map(|(key, value)| StepKind::Env { key, value }),
        word_strategy(1, 8).prop_map(|path| StepKind::Workdir(format!("/{path}"))),
        word_strategy(1, 8).prop_map(StepKind::User),
        (
            word_strategy(1, 8),
            word_strategy(1, 8),
            0_u16..0o10000_u16,
            any::<bool>(),
        )
            .prop_map(|(source, destination, mode, has_mode)| StepKind::Add {
                source,
                destination: format!("/{destination}"),
                mode: has_mode.then_some(u32::from(mode)),
            }),
        (word_strategy(1, 8), word_strategy(1, 8)).prop_map(|(host, file)| StepKind::Fetch {
            url: format!("https://{host}.example/{file}"),
            sha256: "0123456789abcdef".repeat(4),
            destination: format!("/{file}"),
        }),
        (words_strategy(1, 3), any::<bool>(), word_strategy(1, 12)).prop_map(
            |(shell, host, script)| StepKind::Run {
                shell,
                network: if host {
                    NetworkMode::Host
                } else {
                    NetworkMode::None
                },
                script,
            }
        ),
    ];
    (
        from,
        proptest::collection::vec(body, 0..5),
        proptest::option::of(proptest::collection::vec(word_strategy(1, 6), 1..3)),
        proptest::option::of(word_strategy(1, 6)),
    )
        .prop_map(|(from, body, cmd, kernel)| {
            let mut kinds = vec![from];
            kinds.extend(body);
            if let Some(cmd) = cmd {
                kinds.push(StepKind::Cmd(cmd));
            }
            if let Some(kernel) = kernel {
                kinds.push(StepKind::Kernel(kernel));
            }
            let steps = kinds
                .into_iter()
                .enumerate()
                .map(|(index, kind)| Step {
                    line: u32::try_from(index + 1).unwrap_or(u32::MAX),
                    kind,
                })
                .collect();
            Sandboxfile { steps }
        })
}

/// One word of the safe alphabet.
fn word_strategy(min: usize, max: usize) -> impl Strategy<Value = String> {
    proptest::collection::vec(
        proptest::sample::select(&['a', 'b', 'c', '0', '1', '_', '-', '.', ':']),
        min..max,
    )
    .prop_map(|characters| characters.into_iter().collect())
}

/// A value that may hold spaces, quotes and a backslash.
fn value_strategy(min: usize, max: usize) -> impl Strategy<Value = String> {
    proptest::collection::vec(
        proptest::sample::select(&['a', 'b', '0', ' ', '"', '\\', '#', '/', '=']),
        min..max,
    )
    .prop_map(|characters| characters.into_iter().collect())
}

/// A shell argument vector.
fn words_strategy(min: usize, max: usize) -> impl Strategy<Value = Vec<String>> {
    proptest::collection::vec(word_strategy(1, 6), min..max)
}

#[test]
fn parse_agent_rpc_release_base_without_image_prefix() {
    use foundation_sandbox::shared::sandboxfile::{BaseRef, Sandboxfile, StepKind};
    use foundation_sandbox::shared::spec::ImageRef;
    let base = "ewe/agent-rpc:0.0.5";
    let parsed = Sandboxfile::parse(&format!("FROM {base}\n")).unwrap();
    assert_eq!(
        parsed.steps[0].kind,
        StepKind::From(BaseRef::Image(ImageRef::Tag(base.to_string()))),
    );
    for invalid in ["latest", "0.5", "0.0.05", "0.0.5-alpha"] {
        assert!(Sandboxfile::parse(&format!("FROM ewe/agent-rpc:{invalid}\n")).is_err());
    }
}

#[test]
fn versioned_program_presets_keep_their_selector_separate_from_local_image_tags() {
    let name = "ewe/http-identity:1.0.0";
    for (selector, expected) in [
        (name.to_string(), BaseRef::Preset(name.to_string())),
        (
            format!("image:{name}"),
            BaseRef::Image(ImageRef::Tag(name.to_string())),
        ),
    ] {
        let source = format!("FROM {selector}\n");
        let recipe = Sandboxfile::parse(&source).unwrap();
        assert_eq!(recipe.steps[0].kind, StepKind::From(expected));
        assert_eq!(recipe.print(), source);
    }
}

#[test]
fn parses_and_prints_ewe_cloudflare_inline_directives() {
    use foundation_sandbox::shared::sandboxfile::{
        DurableObjectBind, DurableObjectMigrate, EweCloudflareConfig, MigrationKind,
    };

    let source = "\
FROM ewe/Cloudflare:0.5.0
COMPATIBILITY_DATE 2025-05-01
MAIN build/worker/shim.mjs
BIND DO PROMISE_SERVER PromiseServerDo
BIND DO PROMISE_WORKERS PromiseWorkerDo external-worker
MIGRATE v1 sqlite PromiseServerDo PromiseWorkerDo
MIGRATE v2 class LegacyDo
ADD src ./src
";
    let recipe = Sandboxfile::parse(source).expect("inline ewe/Cloudflare recipe parses");
    assert_eq!(recipe.print(), source);
    assert_eq!(
        recipe.worker_tool(),
        Some(&WorkerBase::Ewe("0.5.0".to_string()))
    );
    assert_eq!(
        recipe.base(),
        Some(&BaseRef::Worker(WorkerBase::Ewe("0.5.0".to_string())))
    );
    assert_eq!(recipe.copies(), vec![("src", "./src", None)]);

    let Some(EweCloudflareConfig::Inline(inline)) = recipe.ewe_cloudflare_config() else {
        panic!("expected inline ewe/Cloudflare configuration");
    };
    assert_eq!(inline.compatibility_date.as_deref(), Some("2025-05-01"));
    assert_eq!(
        inline.main.as_deref(),
        Some(std::path::Path::new("build/worker/shim.mjs"))
    );
    assert_eq!(
        inline.bindings,
        vec![
            DurableObjectBind {
                name: "PROMISE_SERVER".to_string(),
                class_name: "PromiseServerDo".to_string(),
                script_name: None,
            },
            DurableObjectBind {
                name: "PROMISE_WORKERS".to_string(),
                class_name: "PromiseWorkerDo".to_string(),
                script_name: Some("external-worker".to_string()),
            },
        ]
    );
    assert_eq!(
        inline.migrations,
        vec![
            DurableObjectMigrate {
                tag: "v1".to_string(),
                kind: MigrationKind::Sqlite,
                classes: vec!["PromiseServerDo".to_string(), "PromiseWorkerDo".to_string()],
            },
            DurableObjectMigrate {
                tag: "v2".to_string(),
                kind: MigrationKind::Class,
                classes: vec!["LegacyDo".to_string()],
            },
        ]
    );
}

#[test]
fn parses_and_prints_ewe_cloudflare_config_file_mode() {
    use foundation_sandbox::shared::sandboxfile::EweCloudflareConfig;

    let source = "FROM ewe/Cloudflare:0.5.0\nCONFIG cloudflare.toml\n";
    let recipe = Sandboxfile::parse(source).expect("CONFIG recipe parses");
    assert_eq!(recipe.print(), source);
    assert_eq!(
        recipe.ewe_cloudflare_config(),
        Some(EweCloudflareConfig::ConfigFile(std::path::PathBuf::from(
            "cloudflare.toml"
        )))
    );

    // Duplicate CONFIG and escaping paths are rejected.
    assert!(
        reason("FROM ewe/Cloudflare:0.5.0\nCONFIG a.toml\nCONFIG b.toml\n")
            .contains("more than one CONFIG")
    );
    assert!(reason("FROM ewe/Cloudflare:0.5.0\nCONFIG /etc/cf.toml\n").contains("relative"));
    assert!(reason("FROM ewe/Cloudflare:0.5.0\nCONFIG ../cf.toml\n").contains("relative"));
}

#[test]
fn rejects_mixing_config_and_inline_ewe_cloudflare_directives() {
    let inline_lines = [
        "NAME cf-multitenant-auth-app",
        "COMPATIBILITY_DATE 2025-05-01",
        "MAIN build/worker/shim.mjs",
        "BIND DO PROMISE_SERVER PromiseServerDo",
        "MIGRATE v1 sqlite PromiseServerDo",
        "VAR APP_ENV=production",
        "ENV APP_ENV=production",
    ];
    for directive in inline_lines {
        let config_first =
            format!("FROM ewe/Cloudflare:0.5.0\nCONFIG cloudflare.toml\n{directive}\n");
        assert!(
            reason(&config_first).contains("cannot be combined with CONFIG"),
            "expected conflict for {config_first}"
        );
        let inline_first =
            format!("FROM ewe/Cloudflare:0.5.0\n{directive}\nCONFIG cloudflare.toml\n");
        assert!(
            reason(&inline_first).contains("cannot be combined with inline"),
            "expected conflict for {inline_first}"
        );
    }
}

#[test]
fn rejects_ewe_cloudflare_directives_on_other_bases() {
    let bases = [
        "FROM Cloudflare/wrangler:4.170.0",
        "FROM alpine:3.22",
        "FROM ewe/http-identity:1.0.0",
    ];
    let directives = [
        "CONFIG cloudflare.toml",
        "NAME cf-multitenant-auth-app",
        "COMPATIBILITY_DATE 2025-05-01",
        "MAIN build/worker/shim.mjs",
        "BIND DO PROMISE_SERVER PromiseServerDo",
        "MIGRATE v1 sqlite PromiseServerDo",
        "VAR APP_ENV=production",
    ];
    for base in bases {
        for directive in directives {
            let source = format!("{base}\n{directive}\n");
            let error = reason(&source);
            assert!(
                error.contains("only valid with FROM ewe/Cloudflare:<version>"),
                "unexpected error for `{source}`: {error}"
            );
        }
    }
}

#[test]
fn validates_ewe_cloudflare_directive_arguments_and_multiplicity() {
    assert!(
        reason("FROM ewe/Cloudflare:0.5.0\nCOMPATIBILITY_DATE 2025-13-01\n").contains("YYYY-MM-DD")
    );
    assert!(reason(
        "FROM ewe/Cloudflare:0.5.0\nCOMPATIBILITY_DATE 2025-05-01\nCOMPATIBILITY_DATE 2025-05-02\n"
    )
    .contains("more than one COMPATIBILITY_DATE"));
    assert!(reason("FROM ewe/Cloudflare:0.5.0\nMAIN /abs/shim.mjs\n").contains("relative"));
    assert!(reason("FROM ewe/Cloudflare:0.5.0\nMAIN ../shim.mjs\n").contains("relative"));
    assert!(
        reason("FROM ewe/Cloudflare:0.5.0\nMAIN a.mjs\nMAIN b.mjs\n")
            .contains("more than one MAIN")
    );
    assert!(reason("FROM ewe/Cloudflare:0.5.0\nBIND KV MY_KV id\n").contains("only supports DO"));
    assert!(
        reason("FROM ewe/Cloudflare:0.5.0\nMIGRATE v1 invalid MyDo\n").contains("sqlite or class")
    );
    assert!(reason("FROM ewe/Cloudflare:0.5.0\nMIGRATE v1 sqlite\n")
        .contains("at least one class name"));
}

#[test]
fn parses_and_prints_ewe_cloudflare_send_email_bindings() {
    use foundation_sandbox::shared::sandboxfile::{EweCloudflareConfig, SendEmailBind};

    let source = "\
FROM ewe/Cloudflare:0.5.0
COMPATIBILITY_DATE 2026-05-12
MAIN build/worker/shim.mjs
BIND SEND_EMAIL SEND_EMAIL
BIND SEND_EMAIL ALERT_EMAIL alerts@example.com
BIND SEND_EMAIL TEAM_EMAIL alice@example.com bob@example.com
";
    let recipe = Sandboxfile::parse(source).expect("BIND SEND_EMAIL recipe parses");
    assert_eq!(recipe.print(), source);

    let Some(EweCloudflareConfig::Inline(inline)) = recipe.ewe_cloudflare_config() else {
        panic!("expected inline ewe/Cloudflare configuration");
    };
    assert_eq!(
        inline.send_email_bindings,
        vec![
            SendEmailBind {
                name: "SEND_EMAIL".to_string(),
                destination_address: None,
                allowed_destination_addresses: Vec::new(),
            },
            SendEmailBind {
                name: "ALERT_EMAIL".to_string(),
                destination_address: Some("alerts@example.com".to_string()),
                allowed_destination_addresses: Vec::new(),
            },
            SendEmailBind {
                name: "TEAM_EMAIL".to_string(),
                destination_address: None,
                allowed_destination_addresses: vec![
                    "alice@example.com".to_string(),
                    "bob@example.com".to_string(),
                ],
            },
        ]
    );

    assert!(
        reason("FROM ewe/Cloudflare:0.5.0\nBIND SEND_EMAIL\n").contains("BIND SEND_EMAIL needs")
    );
    assert!(
        reason("FROM ewe/Cloudflare:0.5.0\nBIND SEND_EMAIL \"   \"\n")
            .contains("non-empty binding name")
    );
    assert!(
        reason("FROM ewe/Cloudflare:0.5.0\nBIND SEND_EMAIL SEND_EMAIL \"  \"\n")
            .contains("destination address is empty")
    );
    assert!(reason(
        "FROM ewe/Cloudflare:0.5.0\nCONFIG cloudflare.toml\nBIND SEND_EMAIL SEND_EMAIL\n"
    )
    .contains("cannot be combined with CONFIG"));
    assert!(reason("FROM alpine:3.22\nBIND SEND_EMAIL SEND_EMAIL\n")
        .contains("only valid with FROM ewe/Cloudflare:<version>"));
}

#[test]
fn parses_and_prints_ewe_cloudflare_inline_vars() {
    use foundation_sandbox::shared::sandboxfile::EweCloudflareConfig;
    use std::collections::BTreeMap;

    let source = "\
FROM ewe/Cloudflare:0.5.0
COMPATIBILITY_DATE 2026-05-12
MAIN build/worker/shim.mjs
ENV APP_MODE=production
ENV TENANT_NAME=\"Acme Corp\"
VAR REGION=us-east
VAR DISPLAY_NAME \"Auth Control Plane\"
VAR EMPTY \"\"
VAR EQUALS x=y
";
    let recipe = Sandboxfile::parse(source).expect("inline ENV and VAR recipe parses");
    let printed = recipe.print();
    assert_eq!(
        printed,
        "\
FROM ewe/Cloudflare:0.5.0
COMPATIBILITY_DATE 2026-05-12
MAIN build/worker/shim.mjs
ENV APP_MODE=production
ENV TENANT_NAME=\"Acme Corp\"
VAR REGION=us-east
VAR DISPLAY_NAME=\"Auth Control Plane\"
VAR EMPTY=\"\"
VAR EQUALS=x=y
"
    );
    let reparsed = Sandboxfile::parse(&printed).expect("canonical printed recipe reparses");
    assert_eq!(reparsed, recipe);

    let Some(EweCloudflareConfig::Inline(inline)) = recipe.ewe_cloudflare_config() else {
        panic!("expected inline ewe/Cloudflare configuration");
    };
    let expected_vars = BTreeMap::from([
        ("APP_MODE".to_string(), "production".to_string()),
        ("DISPLAY_NAME".to_string(), "Auth Control Plane".to_string()),
        ("EMPTY".to_string(), String::new()),
        ("EQUALS".to_string(), "x=y".to_string()),
        ("REGION".to_string(), "us-east".to_string()),
        ("TENANT_NAME".to_string(), "Acme Corp".to_string()),
    ]);
    assert_eq!(inline.vars, expected_vars);

    assert!(reason("FROM ewe/Cloudflare:0.5.0\nVAR\n").contains("KEY=value or KEY value"));
    assert!(reason("FROM ewe/Cloudflare:0.5.0\nVAR NOVALUE\n").contains("KEY=value or KEY value"));
    assert!(reason("FROM ewe/Cloudflare:0.5.0\nVAR =value\n").contains("VAR key is empty"));
}

#[test]
fn parses_and_validates_ewe_cloudflare_name() {
    use foundation_sandbox::shared::sandboxfile::EweCloudflareConfig;

    let source = "\
FROM ewe/Cloudflare:0.5.0
NAME cf-multitenant-auth-app
COMPATIBILITY_DATE 2026-05-12
MAIN build/index.js
";
    let recipe = Sandboxfile::parse(source).expect("NAME recipe parses");
    assert_eq!(recipe.print(), source);
    let Some(EweCloudflareConfig::Inline(inline)) = recipe.ewe_cloudflare_config() else {
        panic!("expected inline ewe/Cloudflare configuration");
    };
    assert_eq!(inline.name.as_deref(), Some("cf-multitenant-auth-app"));

    assert!(
        reason("FROM ewe/Cloudflare:0.5.0\nNAME a\nNAME b\n").contains("more than one NAME")
    );
    for invalid in [
        "NAME",
        "NAME a b",
        "NAME UpperCase",
        "NAME -leading",
        "NAME trailing-",
        "NAME bad_underscore",
        "NAME ewe-ph-0123456789abcdef",
        "NAME ewe-wl-0123456789abcdef",
        &format!("NAME {}", "a".repeat(64)),
    ] {
        assert!(
            Sandboxfile::parse(&format!("FROM ewe/Cloudflare:0.5.0\n{invalid}\n")).is_err(),
            "expected invalid NAME to fail: {invalid}"
        );
    }
    assert!(
        reason("FROM ewe/Cloudflare:0.5.0\nNAME ewe-ph-control-plane\n")
            .contains("reserved platform prefixes")
    );
    assert!(
        reason("FROM ewe/Cloudflare:0.5.0\nNAME ewe-wl-receipt-worker\n")
            .contains("reserved platform prefixes")
    );
}

#[test]
fn rejects_unmatched_quotes_and_line_breaks_in_env_and_var() {
    for invalid in [
        "FROM alpine:3.22\nENV FOO=\"unterminated\n",
        "FROM alpine:3.22\nENV FOO=\"\n",
        "FROM alpine:3.22\nENV FOO=\"escaped\\\"\n",
        "FROM alpine:3.22\nENV FOO=\"a\"trailing\n",
        "FROM alpine:3.22\nENV FOO=bad\rvalue\n",
        "FROM ewe/Cloudflare:0.5.0\nVAR FOO=\"unterminated\n",
        "FROM ewe/Cloudflare:0.5.0\nVAR FOO \"unterminated\n",
        "FROM ewe/Cloudflare:0.5.0\nVAR FOO=\"escaped\\\"\n",
        "FROM ewe/Cloudflare:0.5.0\nVAR FOO \"a\"trailing\n",
        "FROM ewe/Cloudflare:0.5.0\nVAR FOO=bad\rvalue\n",
    ] {
        assert!(
            Sandboxfile::parse(invalid).is_err(),
            "expected malformed ENV/VAR to fail: {invalid:?}"
        );
    }

    // Valid quoted values with escaped quotes and backslashes round-trip cleanly.
    let valid = "\
FROM ewe/Cloudflare:0.5.0
COMPATIBILITY_DATE 2026-05-12
MAIN build/index.js
ENV QUOTED=\"hello \\\"world\\\" \\\\ path\"
VAR ESCAPED=\"line \\\"two\\\"\"
";
    let parsed = Sandboxfile::parse(valid).expect("valid escaped ENV and VAR parse");
    let printed = parsed.print();
    assert_eq!(printed, valid);
    assert_eq!(Sandboxfile::parse(&printed).unwrap(), parsed);
}
