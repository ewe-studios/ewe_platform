//! CLI subcommands for unified `ServiceSurfaceIr` emission (`emit-openapi`, `emit-ts`, `emit-js`, `emit-rust`).

use std::path::PathBuf;

use crate::surface_emit::{
    emit_javascript_client, emit_openapi, emit_rust_client, emit_typescript_client,
    write_emitted_files, JsClientConfig, OpenApiInfo, OpenApiVersion, RustClientConfig,
    TsClientConfig,
};

type BoxedError = Box<dyn std::error::Error + Send + Sync + 'static>;

/// Register `emit-openapi`, `emit-ts`, `emit-js`, and `emit-rust` on a parent `clap::Command`.
#[must_use]
pub fn register_subcommands(cmd: clap::Command) -> clap::Command {
    cmd.subcommand(emit_openapi_command())
        .subcommand(emit_ts_command())
        .subcommand(emit_js_command())
        .subcommand(emit_rust_command())
}

fn emit_openapi_command() -> clap::Command {
    clap::Command::new("emit-openapi")
        .about("Scan Rust sources and emit an OpenAPI 3.1 or 3.2 JSON document")
        .arg(
            clap::Arg::new("input")
                .long("input")
                .short('i')
                .help("Path to a Rust source file or workspace directory")
                .required(true)
                .value_name("PATH"),
        )
        .arg(
            clap::Arg::new("output")
                .long("output")
                .short('o')
                .help("Output path for the OpenAPI JSON file (writes to stdout if omitted)")
                .value_name("PATH"),
        )
        .arg(
            clap::Arg::new("version")
                .long("version")
                .help("OpenAPI version: 3.1 or 3.2")
                .default_value("3.1")
                .value_name("VER"),
        )
        .arg(
            clap::Arg::new("title")
                .long("title")
                .help("API title placed in info.title")
                .default_value("Service API")
                .value_name("TITLE"),
        )
        .arg(
            clap::Arg::new("api-version")
                .long("api-version")
                .help("API version placed in info.version")
                .default_value("0.1.0")
                .value_name("VERSION"),
        )
        .arg(
            clap::Arg::new("server-url")
                .long("server-url")
                .help("Optional primary server URL")
                .value_name("URL"),
        )
}

fn emit_ts_command() -> clap::Command {
    clap::Command::new("emit-ts")
        .about("Scan Rust sources and emit a typed TypeScript client")
        .arg(
            clap::Arg::new("input")
                .long("input")
                .short('i')
                .help("Path to a Rust source file or workspace directory")
                .required(true)
                .value_name("PATH"),
        )
        .arg(
            clap::Arg::new("output-dir")
                .long("output-dir")
                .short('o')
                .help("Directory where generated .ts files will be written")
                .required(true)
                .value_name("DIR"),
        )
        .arg(
            clap::Arg::new("client-name")
                .long("client-name")
                .help("Generated client class name")
                .default_value("ApiClient")
                .value_name("NAME"),
        )
        .arg(
            clap::Arg::new("base-url")
                .long("base-url")
                .help("Optional default base URL")
                .value_name("URL"),
        )
}

fn emit_js_command() -> clap::Command {
    clap::Command::new("emit-js")
        .about("Scan Rust sources and emit a pure JavaScript ES module + JSDoc client")
        .arg(
            clap::Arg::new("input")
                .long("input")
                .short('i')
                .help("Path to a Rust source file or workspace directory")
                .required(true)
                .value_name("PATH"),
        )
        .arg(
            clap::Arg::new("output-dir")
                .long("output-dir")
                .short('o')
                .help("Directory where generated .js files will be written")
                .required(true)
                .value_name("DIR"),
        )
        .arg(
            clap::Arg::new("client-name")
                .long("client-name")
                .help("Generated client class name")
                .default_value("ApiClient")
                .value_name("NAME"),
        )
        .arg(
            clap::Arg::new("base-url")
                .long("base-url")
                .help("Optional default base URL")
                .value_name("URL"),
        )
}

fn emit_rust_command() -> clap::Command {
    clap::Command::new("emit-rust")
        .about("Scan Rust sources and emit a typed Rust client")
        .arg(
            clap::Arg::new("input")
                .long("input")
                .short('i')
                .help("Path to a Rust source file or workspace directory")
                .required(true)
                .value_name("PATH"),
        )
        .arg(
            clap::Arg::new("output-dir")
                .long("output-dir")
                .short('o')
                .help("Directory where generated .rs files will be written")
                .required(true)
                .value_name("DIR"),
        )
        .arg(
            clap::Arg::new("client-name")
                .long("client-name")
                .help("Generated client struct name")
                .default_value("ApiClient")
                .value_name("NAME"),
        )
}

/// Dispatch one of the surface emission subcommands.
///
/// # Errors
/// Returns an error if scanning, validation, emission, or file writing fails.
pub fn run_subcommand(name: &str, matches: &clap::ArgMatches) -> Result<(), BoxedError> {
    let input = PathBuf::from(
        matches
            .get_one::<String>("input")
            .ok_or("missing --input path")?,
    );
    let ir = foundation_codegen::scan_workspace(&input)?;

    match name {
        "emit-openapi" => {
            let version = match matches
                .get_one::<String>("version")
                .map(String::as_str)
                .unwrap_or("3.1")
            {
                "3.1" | "3.1.0" => OpenApiVersion::V3_1,
                "3.2" | "3.2.0" => OpenApiVersion::V3_2,
                other => return Err(format!("unsupported OpenAPI version `{other}` (use 3.1 or 3.2)").into()),
            };
            let title = matches
                .get_one::<String>("title")
                .map_or("Service API", String::as_str);
            let api_version = matches
                .get_one::<String>("api-version")
                .map_or("0.1.0", String::as_str);
            let mut info = OpenApiInfo::new(title, api_version);
            if let Some(url) = matches.get_one::<String>("server-url") {
                info = info.with_server_url(url);
            }
            let spec = emit_openapi(&ir, version, &info)?;
            let rendered = serde_json::to_string_pretty(&spec)?;
            if let Some(out_path) = matches.get_one::<String>("output") {
                let path = PathBuf::from(out_path);
                if let Some(parent) = path.parent() {
                    if !parent.as_os_str().is_empty() {
                        std::fs::create_dir_all(parent)?;
                    }
                }
                std::fs::write(&path, format!("{rendered}\n"))?;
                println!("Wrote OpenAPI {} to {}", version.as_str(), path.display());
            } else {
                println!("{rendered}");
            }
            Ok(())
        }
        "emit-ts" => {
            let out_dir = PathBuf::from(
                matches
                    .get_one::<String>("output-dir")
                    .ok_or("missing --output-dir")?,
            );
            let client_name = matches
                .get_one::<String>("client-name")
                .map_or("ApiClient", String::as_str);
            let mut cfg = TsClientConfig::new(client_name);
            if let Some(url) = matches.get_one::<String>("base-url") {
                cfg = cfg.with_base_url(url);
            }
            let files = emit_typescript_client(&ir, &cfg)?;
            let count = write_emitted_files(&out_dir, &files)?;
            println!("Wrote {count} TypeScript file(s) to {}", out_dir.display());
            Ok(())
        }
        "emit-js" => {
            let out_dir = PathBuf::from(
                matches
                    .get_one::<String>("output-dir")
                    .ok_or("missing --output-dir")?,
            );
            let client_name = matches
                .get_one::<String>("client-name")
                .map_or("ApiClient", String::as_str);
            let mut cfg = JsClientConfig::new(client_name);
            if let Some(url) = matches.get_one::<String>("base-url") {
                cfg = cfg.with_base_url(url);
            }
            let files = emit_javascript_client(&ir, &cfg)?;
            let count = write_emitted_files(&out_dir, &files)?;
            println!("Wrote {count} JavaScript file(s) to {}", out_dir.display());
            Ok(())
        }
        "emit-rust" => {
            let out_dir = PathBuf::from(
                matches
                    .get_one::<String>("output-dir")
                    .ok_or("missing --output-dir")?,
            );
            let client_name = matches
                .get_one::<String>("client-name")
                .map_or("ApiClient", String::as_str);
            let cfg = RustClientConfig::new(client_name);
            let files = emit_rust_client(&ir, &cfg)?;
            let count = write_emitted_files(&out_dir, &files)?;
            println!("Wrote {count} Rust file(s) to {}", out_dir.display());
            Ok(())
        }
        other => Err(format!("unknown surface subcommand `{other}`").into()),
    }
}
