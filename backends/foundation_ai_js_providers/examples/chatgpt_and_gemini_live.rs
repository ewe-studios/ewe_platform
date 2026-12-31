//! Stream responses from `OpenAI` (`ChatGPT`), Google `Gemini`, and Google `Antigravity` through one compliance-verified router.
//!
//! This example runs two compliance-verified provider layers with no mock or demo servers:
//! - Layer 1 executes the official `openai` and `@google/genai` JavaScript (JS) Software Development Kit (SDK)
//!   packages inside an embedded Deno V8 runtime (`gpt-6.3-astra`, `gemini-4-neon`, and
//!   `antigravity-preview-09-2026` through the `@google/genai` Interactions Application Programming Interface (API)).
//! - Layer 2 drives a real local Agent Client Protocol (ACP) Command Line Interface (CLI) harness
//!   such as Google Antigravity (`agy acp` with `gemini-4-neon-high`) through pure Rust over standard
//!   input and output (`stdio`) with `AcpAuthMode::HarnessManagedSubscription`.
//!
//! This program never reads local CLI credential files or operating system (OS) keychains.
//! Supply explicit API keys for `--mode live` and `--mode hybrid`, or run `--mode acp` for a local CLI harness.
//!
//! # Live Antigravity ACP Mode (`agy acp` Gemini 4 Neon)
//!
//! Stream live from Google Antigravity through pure-Rust ACP `stdio`:
//!
//! ```bash
//! cargo run -p foundation_ai_js_providers \
//!   --example chatgpt_and_gemini_live -- \
//!   --mode acp --prompt "Reply in one short sentence confirming you are streaming over Antigravity ACP."
//! ```
//!
//! # Live Cloud JS SDKs (`OpenAI`, Google `Gemini`, and Antigravity Interactions API)
//!
//! Stream `gpt-6.3-astra` and `gemini-4-neon`:
//!
//! ```bash
//! OPENAI_API_KEY=... GEMINI_API_KEY=... cargo run -p foundation_ai_js_providers \
//!   --example chatgpt_and_gemini_live -- \
//!   --mode live --provider both --prompt "Explain Valtron in two sentences."
//! ```
//!
//! Stream Antigravity agent (`antigravity-preview-09-2026`) through `@google/genai` Interactions API:
//!
//! ```bash
//! GEMINI_API_KEY=... cargo run -p foundation_ai_js_providers \
//!   --example chatgpt_and_gemini_live -- \
//!   --mode live --provider antigravity-sdk --prompt "Explain Valtron in two sentences."
//! ```
//!
//! # Live Hybrid Mode (Cloud JS SDKs + Local Antigravity ACP in One Router)
//!
//! ```bash
//! OPENAI_API_KEY=... GEMINI_API_KEY=... cargo run -p foundation_ai_js_providers \
//!   --example chatgpt_and_gemini_live -- \
//!   --mode hybrid --provider both --prompt "Explain Valtron in two sentences."
//! ```
//!
//! # Interactive Chat Loop
//!
//! Omit `--prompt` to start an interactive multi-turn chat loop on standard input:
//!
//! ```bash
//! cargo run -p foundation_ai_js_providers \
//!   --example chatgpt_and_gemini_live -- --mode acp
//! ```

use std::env;
use std::future::poll_fn;
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;
use std::task::Poll;

use foundation_ai::backends::acp::{AcpAuthMode, AcpConfig, AcpHarnessKind, AcpProvider};
use foundation_ai::backends::compliance::{
    ComplianceAuditReport, CompliancePolicy, PreflightVerdict, ProtocolRouterBuilder,
};
use foundation_ai::types::{
    CostStatus, Messages, ModelId, ModelInteraction, ModelOutput, ModelProviders, ModelState,
    ModelStreamBox, ProviderRouter, StopReason, TextContent, ToolDeclarations, UsageCosting,
    UsageReport,
};
use foundation_ai_js_providers::{
    ExecutionLimits, GeminiJsConfig, JsPresets, JsProviderRuntime, MultiLayerRouterBuilder,
    OpenAiJsConfig, RuntimeConfig,
};
use foundation_context::env::{CounterSource, IdSource};
use foundation_context::Ctx;
use foundation_core::valtron::{valtron, Stream};

const DEFAULT_OPENAI_MODEL: &str = "gpt-6.3-astra";
const DEFAULT_GEMINI_MODEL: &str = "gemini-4-neon";
const DEFAULT_ANTIGRAVITY_SDK_MODEL: &str = "antigravity-preview-09-2026";
const DEFAULT_ACP_MODEL: &str = "gemini-4-neon-high";
const DEFAULT_CODEX_MODEL: &str = "gpt-6.3-astra";
const DEFAULT_SYSTEM_PROMPT: &str = "You are a helpful, concise assistant.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RunMode {
    Live,
    Acp,
    Hybrid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AcpHarnessSelection {
    Antigravity,
    CodexAppServer,
    Both,
    Gemini,
    Claude,
    Codex,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProviderSelection {
    Both,
    OpenAi,
    Gemini,
    AntigravitySdk,
    All,
}

impl ProviderSelection {
    const fn includes_openai(self) -> bool {
        matches!(self, Self::Both | Self::OpenAi | Self::All)
    }

    const fn includes_gemini(self) -> bool {
        matches!(self, Self::Both | Self::Gemini | Self::All)
    }

    const fn includes_antigravity_sdk(self) -> bool {
        matches!(self, Self::AntigravitySdk | Self::All)
    }

    const fn needs_gemini_api_key(self) -> bool {
        self.includes_gemini() || self.includes_antigravity_sdk()
    }
}

#[derive(Debug, Clone)]
struct CliOptions {
    mode: RunMode,
    provider: ProviderSelection,
    prompt: Option<String>,
    openai_model: String,
    gemini_model: String,
    antigravity_sdk_model: String,
    codex_model: String,
    acp_harness: Option<AcpHarnessSelection>,
    acp_model: Option<String>,
    acp_cmd: Option<String>,
    acp_args: Vec<String>,
    show_thoughts: bool,
    system: String,
    idle_timeout_ms: u64,
    total_timeout_ms: u64,
}

impl Default for CliOptions {
    fn default() -> Self {
        Self {
            mode: RunMode::Live,
            provider: ProviderSelection::Both,
            prompt: None,
            openai_model: DEFAULT_OPENAI_MODEL.to_string(),
            gemini_model: DEFAULT_GEMINI_MODEL.to_string(),
            antigravity_sdk_model: DEFAULT_ANTIGRAVITY_SDK_MODEL.to_string(),
            codex_model: DEFAULT_CODEX_MODEL.to_string(),
            acp_harness: None,
            acp_model: None,
            acp_cmd: None,
            acp_args: Vec::new(),
            show_thoughts: false,
            system: DEFAULT_SYSTEM_PROMPT.to_string(),
            idle_timeout_ms: 120_000,
            total_timeout_ms: 300_000,
        }
    }
}

enum ParseOutcome {
    Help,
    Options(Box<CliOptions>),
}

struct TargetModel {
    label: String,
    model_id: ModelId,
    provider: ModelProviders,
    history: Vec<Messages>,
}

struct ActiveSession {
    router: ProviderRouter,
    audit: ComplianceAuditReport,
    targets: Vec<TargetModel>,
}

struct StreamSummary {
    reply_text: String,
    elapsed_ms: u128,
    usage: Option<UsageReport>,
    thought_chunks: usize,
}

#[valtron]
async fn main() -> ExitCode {
    let mut stdout = io::stdout();
    let mut stderr = io::stderr();

    let options = match parse_cli_args(env::args().skip(1)) {
        Ok(ParseOutcome::Help) => {
            let _ = write_usage(&mut stdout);
            return ExitCode::SUCCESS;
        }
        Ok(ParseOutcome::Options(opts)) => *opts,
        Err(err) => {
            tracing::error!(error = %err, "invalid command line arguments");
            let _ = writeln!(stderr, "Error: {err}");
            let _ = writeln!(stderr, "Run with --help to see supported options.");
            return ExitCode::from(2);
        }
    };

    let ctx = Ctx::host();
    let mut session = match build_session(&options, &ctx, &mut stderr) {
        Ok(Some(session)) => session,
        Ok(None) => return ExitCode::from(2),
        Err(err) => {
            tracing::error!(error = %err, "failed to initialize provider session");
            let _ = writeln!(stderr, "Initialization error: {err}");
            return ExitCode::from(1);
        }
    };

    if let Err(err) = print_compliance_report(&mut stdout, &session.audit) {
        tracing::error!(error = %err, "failed to write compliance audit report");
        return ExitCode::from(1);
    }

    let run_result = if let Some(prompt) = &options.prompt {
        run_single_turn(
            &session.router,
            &mut session.targets,
            &options.system,
            prompt,
            options.show_thoughts,
            &ctx,
            &mut stdout,
            &mut stderr,
        )
        .await
    } else {
        run_interactive_loop(
            &session.router,
            &mut session.targets,
            &options.system,
            options.show_thoughts,
            &ctx,
            &mut stdout,
            &mut stderr,
        )
        .await
    };

    match run_result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            tracing::error!(error = %err, "streaming execution failed");
            let _ = writeln!(stderr, "\nExecution error: {err}");
            ExitCode::from(1)
        }
    }
}

fn parse_cli_args<I>(args: I) -> Result<ParseOutcome, String>
where
    I: IntoIterator<Item = String>,
{
    let mut opts = CliOptions::default();
    let mut iter = args.into_iter();

    while let Some(arg) = iter.next() {
        let (flag, inline_val) = split_flag(&arg);
        match flag {
            "-h" | "--help" => return Ok(ParseOutcome::Help),
            "--mode" => {
                let value = take_flag_value("--mode", inline_val, &mut iter)?;
                opts.mode = parse_mode(&value)?;
            }
            "--provider" => {
                let value = take_flag_value("--provider", inline_val, &mut iter)?;
                opts.provider = parse_provider(&value)?;
            }
            "--prompt" => {
                let value = take_flag_value("--prompt", inline_val, &mut iter)?;
                opts.prompt = Some(value);
            }
            "--openai-model" => {
                opts.openai_model = take_flag_value("--openai-model", inline_val, &mut iter)?;
            }
            "--gemini-model" => {
                opts.gemini_model = take_flag_value("--gemini-model", inline_val, &mut iter)?;
            }
            "--antigravity-sdk-model" => {
                opts.antigravity_sdk_model =
                    take_flag_value("--antigravity-sdk-model", inline_val, &mut iter)?;
            }
            "--codex-model" => {
                opts.codex_model = take_flag_value("--codex-model", inline_val, &mut iter)?;
            }
            "--acp-harness" => {
                let value = take_flag_value("--acp-harness", inline_val, &mut iter)?;
                opts.acp_harness = Some(parse_acp_harness(&value)?);
            }
            "--acp-model" => {
                opts.acp_model = Some(take_flag_value("--acp-model", inline_val, &mut iter)?);
            }
            "--acp-cmd" => {
                opts.acp_cmd = Some(take_flag_value("--acp-cmd", inline_val, &mut iter)?);
            }
            "--acp-arg" => {
                opts.acp_args
                    .push(take_flag_value("--acp-arg", inline_val, &mut iter)?);
            }
            "--show-thoughts" => {
                opts.show_thoughts = match inline_val {
                    None | Some("true" | "1") => true,
                    Some("false" | "0") => false,
                    Some(other) => {
                        return Err(format!(
                            "unsupported --show-thoughts value '{other}' (expected true or false)"
                        ));
                    }
                };
            }
            "--system" => {
                opts.system = take_flag_value("--system", inline_val, &mut iter)?;
            }
            "--idle-timeout-ms" => {
                let raw = take_flag_value("--idle-timeout-ms", inline_val, &mut iter)?;
                opts.idle_timeout_ms = parse_positive_u64("--idle-timeout-ms", &raw)?;
            }
            "--total-timeout-ms" => {
                let raw = take_flag_value("--total-timeout-ms", inline_val, &mut iter)?;
                opts.total_timeout_ms = parse_positive_u64("--total-timeout-ms", &raw)?;
            }
            other => {
                return Err(format!("unknown option '{other}'"));
            }
        }
    }

    if opts.idle_timeout_ms > opts.total_timeout_ms {
        return Err(format!(
            "--idle-timeout-ms ({}) must not exceed --total-timeout-ms ({})",
            opts.idle_timeout_ms, opts.total_timeout_ms
        ));
    }

    Ok(ParseOutcome::Options(Box::new(opts)))
}

fn parse_positive_u64(flag: &str, raw: &str) -> Result<u64, String> {
    let val = raw
        .trim()
        .parse::<u64>()
        .map_err(|_| format!("option '{flag}' requires a positive integer in milliseconds"))?;
    if val == 0 {
        return Err(format!("option '{flag}' must be greater than zero"));
    }
    Ok(val)
}

fn split_flag(arg: &str) -> (&str, Option<&str>) {
    match arg.split_once('=') {
        Some((flag, val)) if flag.starts_with("--") => (flag, Some(val)),
        _ => (arg, None),
    }
}

fn take_flag_value<I>(flag: &str, inline_val: Option<&str>, iter: &mut I) -> Result<String, String>
where
    I: Iterator<Item = String>,
{
    if let Some(val) = inline_val {
        return Ok(val.to_string());
    }
    iter.next()
        .ok_or_else(|| format!("option '{flag}' requires a value"))
}

fn parse_mode(value: &str) -> Result<RunMode, String> {
    match value {
        "live" => Ok(RunMode::Live),
        "acp" => Ok(RunMode::Acp),
        "hybrid" => Ok(RunMode::Hybrid),
        other => Err(format!(
            "unsupported --mode '{other}' (expected live, acp, or hybrid)"
        )),
    }
}

fn parse_acp_harness(value: &str) -> Result<AcpHarnessSelection, String> {
    match value {
        "antigravity" => Ok(AcpHarnessSelection::Antigravity),
        "codex-app-server" => Ok(AcpHarnessSelection::CodexAppServer),
        "both" => Ok(AcpHarnessSelection::Both),
        "gemini" => Ok(AcpHarnessSelection::Gemini),
        "claude" => Ok(AcpHarnessSelection::Claude),
        "codex" => Ok(AcpHarnessSelection::Codex),
        "custom" => Ok(AcpHarnessSelection::Custom),
        other => Err(format!(
            "unsupported --acp-harness '{other}' (expected antigravity, codex-app-server, both, gemini, claude, codex, or custom)"
        )),
    }
}

fn parse_provider(value: &str) -> Result<ProviderSelection, String> {
    match value {
        "both" => Ok(ProviderSelection::Both),
        "openai" => Ok(ProviderSelection::OpenAi),
        "gemini" => Ok(ProviderSelection::Gemini),
        "antigravity-sdk" => Ok(ProviderSelection::AntigravitySdk),
        "all" => Ok(ProviderSelection::All),
        other => Err(format!(
            "unsupported --provider '{other}' (expected both, openai, gemini, antigravity-sdk, or all)"
        )),
    }
}

fn write_usage(out: &mut impl Write) -> io::Result<()> {
    writeln!(
        out,
        concat!(
            "Usage: chatgpt_and_gemini_live [OPTIONS]\n",
            "\n",
            "Stream live responses from OpenAI (ChatGPT), Google Gemini, Google\n",
            "Antigravity Interactions API, and a local ACP CLI harness through one\n",
            "compliance-verified ProviderRouter.\n",
            "\n",
            "Options:\n",
            "  --help                        Show this help text and exit with status 0\n",
            "  --mode <live|acp|hybrid>      Select execution mode (default: live)\n",
            "  --provider <both|openai|gemini|antigravity-sdk|all>\n",
            "                                Select JS SDK cloud providers (default: both)\n",
            "  --prompt <text>               Run one prompt; omit for interactive chat\n",
            "  --openai-model <id>           OpenAI JS SDK model identifier (default: {})\n",
            "  --gemini-model <id>           Gemini JS SDK model identifier (default: {})\n",
            "  --antigravity-sdk-model <id>  Antigravity Interactions agent identifier (default: {})\n",
            "  --codex-model <id>            Codex App-Server sub-model identifier (default: {})\n",
            "  --acp-harness <antigravity|codex-app-server|both|gemini|claude|codex|custom>\n",
            "                                Select ACP CLI harness (default: antigravity)\n",
            "  --acp-model <id>              Sub-model sent via session/set_model\n",
            "                                (default for antigravity: {})\n",
            "  --acp-cmd <binary>            Override ACP binary or run custom harness\n",
            "  --acp-arg <arg>               Argument for the ACP binary (repeatable)\n",
            "  --show-thoughts               Print streamed reasoning chunks\n",
            "  --system <text>               System instruction sent with each turn\n",
            "  --idle-timeout-ms <ms>        Idle stream chunk timeout in ms (default: 120000)\n",
            "  --total-timeout-ms <ms>       Total execution deadline in ms (default: 300000)\n",
            "\n",
            "Examples:\n",
            "  cargo run -p foundation_ai_js_providers --example chatgpt_and_gemini_live -- \\\n",
            "    --mode acp --acp-harness both --prompt \"Say hello in one short sentence.\"\n",
            "\n",
            "  OPENAI_API_KEY=... GEMINI_API_KEY=... cargo run -p foundation_ai_js_providers \\\n",
            "    --example chatgpt_and_gemini_live -- --mode live --prompt \"Explain Valtron.\"\n",
            "\n",
            "  GEMINI_API_KEY=... cargo run -p foundation_ai_js_providers \\\n",
            "    --example chatgpt_and_gemini_live -- --mode live --provider antigravity-sdk \\\n",
            "    --prompt \"Explain Valtron.\"\n",
            "\n",
            "  OPENAI_API_KEY=... GEMINI_API_KEY=... cargo run -p foundation_ai_js_providers \\\n",
            "    --example chatgpt_and_gemini_live -- --mode hybrid --prompt \"Explain Valtron.\""
        ),
        DEFAULT_OPENAI_MODEL,
        DEFAULT_GEMINI_MODEL,
        DEFAULT_ANTIGRAVITY_SDK_MODEL,
        DEFAULT_CODEX_MODEL,
        DEFAULT_ACP_MODEL
    )
}

fn build_session(
    options: &CliOptions,
    ctx: &Ctx,
    stderr: &mut impl Write,
) -> Result<Option<ActiveSession>, String> {
    match options.mode {
        RunMode::Live => build_live_session(options, ctx, stderr),
        RunMode::Acp => build_acp_session(options, ctx, stderr),
        RunMode::Hybrid => build_hybrid_session(options, ctx, stderr),
    }
}

fn read_non_empty_env(name: &str) -> Option<String> {
    env::var(name)
        .ok()
        .map(|val| val.trim().to_string())
        .filter(|val| !val.is_empty())
}

fn collect_live_keys(
    options: &CliOptions,
    stderr: &mut impl Write,
) -> Option<(Option<String>, Option<String>)> {
    // Read only explicit environment keys. Never read ~/.codex, ~/.gemini, ~/.claude, or keychains.
    let openai_key = if options.provider.includes_openai() {
        read_non_empty_env("OPENAI_API_KEY")
    } else {
        None
    };
    let gemini_key = if options.provider.needs_gemini_api_key() {
        read_non_empty_env("GEMINI_API_KEY").or_else(|| read_non_empty_env("GOOGLE_API_KEY"))
    } else {
        None
    };

    let mut missing = Vec::new();
    if options.provider.includes_openai() && openai_key.is_none() {
        missing.push("OPENAI_API_KEY");
    }
    if options.provider.needs_gemini_api_key() && gemini_key.is_none() {
        missing.push("GEMINI_API_KEY (or GOOGLE_API_KEY)");
    }

    if !missing.is_empty() {
        tracing::warn!(
            ?missing,
            "cloud SDK mode aborted because required API keys are missing"
        );
        let _ = write_missing_keys_guidance(stderr, &missing);
        return None;
    }

    Some((openai_key, gemini_key))
}

fn build_execution_limits(options: &CliOptions) -> ExecutionLimits {
    let defaults = ExecutionLimits::default();
    defaults
        .clone()
        .with_max_total_deadline_ms(options.total_timeout_ms.max(defaults.max_total_deadline_ms))
        .with_max_idle_chunk_timeout_ms(
            options
                .idle_timeout_ms
                .max(defaults.max_idle_chunk_timeout_ms),
        )
        .with_total_deadline_ms(options.total_timeout_ms)
        .with_idle_chunk_timeout_ms(options.idle_timeout_ms)
}

fn stage_cloud_sdk_providers(
    mut builder: MultiLayerRouterBuilder,
    options: &CliOptions,
    limits: &ExecutionLimits,
    runtime: &Arc<JsProviderRuntime>,
    ctx: &Ctx,
    openai_key: Option<String>,
    gemini_key: Option<String>,
) -> (MultiLayerRouterBuilder, Vec<TargetModel>) {
    let mut targets = Vec::new();

    if let Some(key) = openai_key {
        let cfg = OpenAiJsConfig::api_key(key).with_limits(limits.clone());
        builder = builder.with_openai_js_config(Arc::clone(runtime), ctx.clone(), cfg);
        targets.push(TargetModel {
            label: "OpenAI (ChatGPT Astra via openai JS SDK in Deno V8)".to_string(),
            model_id: ModelId::from(options.openai_model.clone()),
            provider: ModelProviders::OPENAI,
            history: Vec::new(),
        });
    }

    if let Some(key) = gemini_key {
        let cfg = GeminiJsConfig::api_key(key).with_limits(limits.clone());
        builder = builder.with_gemini_js_config(Arc::clone(runtime), ctx.clone(), cfg);
        if options.provider.includes_gemini() {
            targets.push(TargetModel {
                label: "Google Gemini (via @google/genai JS SDK in Deno V8)".to_string(),
                model_id: ModelId::from(options.gemini_model.clone()),
                provider: ModelProviders::GOOGLE,
                history: Vec::new(),
            });
        }
        if options.provider.includes_antigravity_sdk() {
            targets.push(TargetModel {
                label: "Google Antigravity (via @google/genai Interactions API in Deno V8)"
                    .to_string(),
                model_id: ModelId::from(options.antigravity_sdk_model.clone()),
                provider: ModelProviders::GOOGLE,
                history: Vec::new(),
            });
        }
    }

    (builder, targets)
}

fn build_live_session(
    options: &CliOptions,
    ctx: &Ctx,
    stderr: &mut impl Write,
) -> Result<Option<ActiveSession>, String> {
    let Some((openai_key, gemini_key)) = collect_live_keys(options, stderr) else {
        return Ok(None);
    };

    let limits = build_execution_limits(options);
    let runtime_cfg = RuntimeConfig::default().with_default_limits(limits.clone());
    let runtime = Arc::new(
        JsProviderRuntime::native(runtime_cfg, ctx.clone())
            .map_err(|err| format!("failed to start native V8 runtime: {err}"))?,
    );

    let builder =
        MultiLayerRouterBuilder::official_cloud_sdks().with_policy(CompliancePolicy::default());
    let (builder, targets) = stage_cloud_sdk_providers(
        builder, options, &limits, &runtime, ctx, openai_key, gemini_key,
    );

    let built = builder
        .build()
        .map_err(|err| format!("compliance preflight failed: {err}"))?;

    tracing::info!(
        providers = built.audit.provider_count(),
        "live multi-layer router passed compliance preflight"
    );
    Ok(Some(ActiveSession {
        router: built.router,
        audit: built.audit,
        targets,
    }))
}

fn write_missing_keys_guidance(out: &mut impl Write, missing: &[&str]) -> io::Result<()> {
    writeln!(out, "Missing required API key(s):")?;
    for key in missing {
        writeln!(out, "  - {key}")?;
    }
    writeln!(
        out,
        concat!(
            "\n",
            "This example reads only explicit environment variables.\n",
            "It never reads ~/.codex, ~/.gemini, ~/.claude, or OS keychains.\n",
            "\n",
            "Pass explicit key(s):\n",
            "  OPENAI_API_KEY=... GEMINI_API_KEY=... cargo run -p foundation_ai_js_providers \\\n",
            "    --example chatgpt_and_gemini_live -- --mode live --prompt \"Explain Valtron.\"\n",
            "\n",
            "Or run one cloud provider:\n",
            "  OPENAI_API_KEY=... cargo run -p foundation_ai_js_providers \\\n",
            "    --example chatgpt_and_gemini_live -- --mode live --provider openai --prompt \"Hello!\"\n",
            "  GEMINI_API_KEY=... cargo run -p foundation_ai_js_providers \\\n",
            "    --example chatgpt_and_gemini_live -- --mode live --provider gemini --prompt \"Hello!\"\n",
            "  GEMINI_API_KEY=... cargo run -p foundation_ai_js_providers \\\n",
            "    --example chatgpt_and_gemini_live -- --mode live --provider antigravity-sdk --prompt \"Hello!\"\n",
            "\n",
            "Or run live local Google Antigravity ACP with zero API keys:\n",
            "  cargo run -p foundation_ai_js_providers \\\n",
            "    --example chatgpt_and_gemini_live -- --mode acp --prompt \"Hello!\""
        )
    )
}

fn apply_acp_overrides(mut cfg: AcpConfig, options: &CliOptions) -> AcpConfig {
    if let Some(cmd) = options
        .acp_cmd
        .as_deref()
        .map(str::trim)
        .filter(|val| !val.is_empty())
    {
        cfg = cfg.with_command(cmd);
    }
    if !options.acp_args.is_empty() {
        cfg = cfg.with_args(options.acp_args.clone());
    }
    cfg
}

fn write_custom_acp_guidance(out: &mut impl Write) -> io::Result<()> {
    writeln!(
        out,
        concat!(
            "Missing required --acp-cmd <binary> for --acp-harness custom.\n",
            "\n",
            "Examples:\n",
            "  cargo run -p foundation_ai_js_providers \\\n",
            "    --example chatgpt_and_gemini_live -- \\\n",
            "    --mode acp --prompt \"Hello!\"\n",
            "\n",
            "  cargo run -p foundation_ai_js_providers \\\n",
            "    --example chatgpt_and_gemini_live -- \\\n",
            "    --mode acp --acp-cmd gemini --acp-arg --experimental-acp --prompt \"Hello!\""
        )
    )
}

fn resolve_acp_harness_selection(options: &CliOptions) -> AcpHarnessSelection {
    options.acp_harness.unwrap_or_else(|| {
        if options.acp_cmd.is_some() {
            AcpHarnessSelection::Custom
        } else {
            AcpHarnessSelection::Antigravity
        }
    })
}

fn build_dual_acp_providers_and_targets(
    options: &CliOptions,
    ctx: &Ctx,
) -> (Vec<AcpProvider>, Vec<TargetModel>) {
    let ag_model = options
        .acp_model
        .as_deref()
        .map(str::trim)
        .filter(|val| !val.is_empty())
        .unwrap_or(DEFAULT_ACP_MODEL);
    let codex_model = options.codex_model.trim();
    let codex_sub_model = if codex_model.is_empty() {
        DEFAULT_CODEX_MODEL
    } else {
        codex_model
    };
    let ag_provider = AcpProvider::new(
        AcpConfig::new(AcpHarnessKind::Antigravity)
            .with_auth_mode(AcpAuthMode::HarnessManagedSubscription),
        ctx.clone(),
    );
    let codex_provider = AcpProvider::new(
        AcpConfig::new(AcpHarnessKind::CodexAppServer)
            .with_auth_mode(AcpAuthMode::HarnessManagedSubscription),
        ctx.clone(),
    );
    let ag_target = TargetModel {
        label: "Google Antigravity (agy acp via pure-Rust ACP stdio)".to_string(),
        model_id: ModelId::from(format!("acp:antigravity/{ag_model}")),
        provider: ModelProviders::ACP,
        history: Vec::new(),
    };
    let codex_target = TargetModel {
        label: "OpenAI Codex App-Server (codex app-server via pure-Rust ACP stdio)".to_string(),
        model_id: ModelId::from(format!("acp:codex-app-server/{codex_sub_model}")),
        provider: ModelProviders::ACP,
        history: Vec::new(),
    };
    (
        vec![ag_provider, codex_provider],
        vec![ag_target, codex_target],
    )
}

fn build_standard_acp_config(kind: AcpHarnessKind, options: &CliOptions) -> AcpConfig {
    apply_acp_overrides(
        AcpConfig::new(kind).with_auth_mode(AcpAuthMode::HarnessManagedSubscription),
        options,
    )
}

fn build_acp_providers_and_targets(
    options: &CliOptions,
    ctx: &Ctx,
    stderr: &mut impl Write,
) -> Option<(Vec<AcpProvider>, Vec<TargetModel>)> {
    let harness_sel = resolve_acp_harness_selection(options);
    if harness_sel == AcpHarnessSelection::Both {
        return Some(build_dual_acp_providers_and_targets(options, ctx));
    }

    let explicit_model = options
        .acp_model
        .as_deref()
        .map(str::trim)
        .filter(|val| !val.is_empty())
        .map(str::to_string);
    let codex_sub_model = {
        let trimmed = options.codex_model.trim();
        if trimmed.is_empty() {
            DEFAULT_CODEX_MODEL.to_string()
        } else {
            trimmed.to_string()
        }
    };

    let (acp_config, label, sub_model) = match harness_sel {
        AcpHarnessSelection::Antigravity => (
            build_standard_acp_config(AcpHarnessKind::Antigravity, options),
            "Google Antigravity (agy acp via pure-Rust ACP stdio)".to_string(),
            explicit_model.or_else(|| Some(DEFAULT_ACP_MODEL.to_string())),
        ),
        AcpHarnessSelection::CodexAppServer => (
            build_standard_acp_config(AcpHarnessKind::CodexAppServer, options),
            "OpenAI Codex App-Server (codex app-server via pure-Rust ACP stdio)".to_string(),
            explicit_model.or(Some(codex_sub_model)),
        ),
        AcpHarnessSelection::Both => unreachable!(),
        AcpHarnessSelection::Gemini => (
            build_standard_acp_config(AcpHarnessKind::GeminiCli, options),
            "Google Gemini CLI (via pure-Rust ACP stdio)".to_string(),
            explicit_model,
        ),
        AcpHarnessSelection::Claude => (
            build_standard_acp_config(AcpHarnessKind::ClaudeCode, options),
            "Anthropic Claude Code (via pure-Rust ACP stdio)".to_string(),
            explicit_model,
        ),
        AcpHarnessSelection::Codex => (
            build_standard_acp_config(AcpHarnessKind::Codex, options),
            "OpenAI Codex (via pure-Rust ACP stdio)".to_string(),
            explicit_model,
        ),
        AcpHarnessSelection::Custom => {
            let Some(cmd) = options
                .acp_cmd
                .as_deref()
                .map(str::trim)
                .filter(|val| !val.is_empty())
            else {
                tracing::warn!("custom acp harness aborted because --acp-cmd is missing");
                let _ = write_custom_acp_guidance(stderr);
                return None;
            };
            let harness_name = derive_harness_name(cmd);
            let cfg = AcpConfig::new(AcpHarnessKind::Custom {
                name: harness_name,
                command: cmd.to_string(),
                default_args: options.acp_args.clone(),
            })
            .with_auth_mode(AcpAuthMode::HarnessManagedSubscription);
            (cfg, format!("ACP CLI Harness ({cmd})"), explicit_model)
        }
    };

    let harness_name = acp_config.harness.name().to_string();
    let command_name = acp_config.resolved_command().to_string();
    let model_id = match sub_model {
        Some(sub) => ModelId::from(format!("acp:{harness_name}/{sub}")),
        None => ModelId::from(format!("acp:{harness_name}")),
    };
    let acp_provider = AcpProvider::new(acp_config, ctx.clone());

    tracing::info!(
        harness = %harness_name,
        command = %command_name,
        model = model_id.name(),
        "prepared ACP harness provider"
    );

    Some((
        vec![acp_provider],
        vec![TargetModel {
            label,
            model_id,
            provider: ModelProviders::ACP,
            history: Vec::new(),
        }],
    ))
}

fn build_acp_session(
    options: &CliOptions,
    ctx: &Ctx,
    stderr: &mut impl Write,
) -> Result<Option<ActiveSession>, String> {
    if resolve_acp_harness_selection(options) == AcpHarnessSelection::Both {
        let built = JsPresets::antigravity_and_codex_acp(ctx.clone())
            .map_err(|err| format!("dual ACP compliance preflight failed: {err}"))?;
        let ag_model = options
            .acp_model
            .as_deref()
            .map(str::trim)
            .filter(|val| !val.is_empty())
            .unwrap_or(DEFAULT_ACP_MODEL);
        let codex_model = options.codex_model.trim();
        let codex_sub = if codex_model.is_empty() {
            DEFAULT_CODEX_MODEL
        } else {
            codex_model
        };
        tracing::info!(
            providers = built.audit.provider_count(),
            "dual ACP harness router passed compliance preflight"
        );
        return Ok(Some(ActiveSession {
            router: built.router,
            audit: built.audit,
            targets: vec![
                TargetModel {
                    label: "Google Antigravity (agy acp via pure-Rust ACP stdio)".to_string(),
                    model_id: ModelId::from(format!("acp:antigravity/{ag_model}")),
                    provider: ModelProviders::ACP,
                    history: Vec::new(),
                },
                TargetModel {
                    label: "OpenAI Codex App-Server (codex app-server via pure-Rust ACP stdio)"
                        .to_string(),
                    model_id: ModelId::from(format!("acp:codex-app-server/{codex_sub}")),
                    provider: ModelProviders::ACP,
                    history: Vec::new(),
                },
            ],
        }));
    }

    let Some((acp_providers, acp_targets)) = build_acp_providers_and_targets(options, ctx, stderr)
    else {
        return Ok(None);
    };

    let mut builder = ProtocolRouterBuilder::acp_only().with_policy(CompliancePolicy::default());
    for acp_provider in acp_providers {
        builder = builder.with_acp_provider(acp_provider);
    }
    let built = builder
        .build()
        .map_err(|err| format!("ACP compliance preflight failed: {err}"))?;

    tracing::info!(
        providers = built.audit.provider_count(),
        "ACP harness router passed compliance preflight"
    );

    Ok(Some(ActiveSession {
        router: built.router,
        audit: built.audit,
        targets: acp_targets,
    }))
}

fn build_hybrid_session(
    options: &CliOptions,
    ctx: &Ctx,
    stderr: &mut impl Write,
) -> Result<Option<ActiveSession>, String> {
    let Some((openai_key, gemini_key)) = collect_live_keys(options, stderr) else {
        return Ok(None);
    };

    let Some((acp_providers, acp_targets)) = build_acp_providers_and_targets(options, ctx, stderr)
    else {
        return Ok(None);
    };

    let limits = build_execution_limits(options);
    let runtime_cfg = RuntimeConfig::default().with_default_limits(limits.clone());
    let runtime = Arc::new(
        JsProviderRuntime::native(runtime_cfg, ctx.clone())
            .map_err(|err| format!("failed to start native V8 runtime: {err}"))?,
    );

    let builder = MultiLayerRouterBuilder::hybrid_sdk_and_harnesses()
        .with_policy(CompliancePolicy::default());
    let (mut builder, mut targets) = stage_cloud_sdk_providers(
        builder, options, &limits, &runtime, ctx, openai_key, gemini_key,
    );

    for acp_provider in acp_providers {
        builder = builder.with_acp_provider(acp_provider);
    }
    targets.extend(acp_targets);

    let built = builder
        .build()
        .map_err(|err| format!("hybrid compliance preflight failed: {err}"))?;

    tracing::info!(
        providers = built.audit.provider_count(),
        "hybrid multi-layer router passed compliance preflight"
    );

    Ok(Some(ActiveSession {
        router: built.router,
        audit: built.audit,
        targets,
    }))
}

fn derive_harness_name(cmd: &str) -> String {
    let raw = Path::new(cmd)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("acp-harness");
    let cleaned: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "acp-harness".to_string()
    } else {
        cleaned
    }
}

fn print_compliance_report(out: &mut impl Write, audit: &ComplianceAuditReport) -> io::Result<()> {
    writeln!(out, "\nCompliance Audit Report:")?;
    writeln!(
        out,
        "  Zero CLI token extraction verified: {}",
        audit.zero_cli_token_extraction_verified
    )?;
    writeln!(out, "  Approved providers: {}", audit.provider_count())?;
    for verdict in &audit.verdicts {
        let PreflightVerdict::Approved {
            layer,
            provider_name,
            auth_label,
        } = verdict;
        writeln!(
            out,
            "  - provider={provider_name} layer={layer} auth={auth_label}"
        )?;
    }
    out.flush()
}

#[allow(clippy::too_many_arguments)]
async fn run_single_turn(
    router: &ProviderRouter,
    targets: &mut [TargetModel],
    system_prompt: &str,
    prompt: &str,
    show_thoughts: bool,
    ctx: &Ctx,
    out: &mut impl Write,
    stderr: &mut impl Write,
) -> Result<(), String> {
    let mut failed_targets = 0usize;
    let total_targets = targets.len();

    for target in targets.iter_mut() {
        target.history.push(Messages::user(prompt));
        let interaction = build_interaction(system_prompt, &target.history);
        let summary = match stream_target_turn(
            router,
            &target.model_id,
            &target.label,
            interaction,
            show_thoughts,
            ctx,
            out,
        )
        .await
        {
            Ok(summary) => summary,
            Err(err) => {
                let _ = target.history.pop();
                failed_targets = failed_targets.saturating_add(1);
                let _ = writeln!(out, "\n[error: {err}]");
                let _ = out.flush();
                let _ = writeln!(
                    stderr,
                    "Target '{}' [{}] failed: {err}",
                    target.label,
                    target.model_id.name()
                );
                let _ = stderr.flush();
                continue;
            }
        };
        if !summary.reply_text.is_empty() {
            let ids: Arc<dyn IdSource> = ctx.env().map_or_else(
                || Arc::new(CounterSource::new(0)) as Arc<dyn IdSource>,
                |env| env.ids(),
            );
            let usage = summary.usage.clone().unwrap_or_else(|| UsageReport {
                input: 0.0,
                output: 0.0,
                cache_read: 0.0,
                cache_write: 0.0,
                total_tokens: 0.0,
                cost: UsageCosting::zero(CostStatus::Unknown),
            });
            target.history.push(Messages::Assistant {
                id: ids.next_id(),
                model: target.model_id.clone(),
                timestamp: ctx.clock().wall_now(),
                usage,
                content: ModelOutput::Text(TextContent {
                    content: summary.reply_text.clone(),
                    signature: None,
                }),
                stop_reason: StopReason::Stop,
                provider: target.provider.clone(),
                error_detail: None,
                signature: None,
                metadata: None,
            });
        }
        write_turn_summary(out, &summary).map_err(|err| err.to_string())?;
    }

    if failed_targets > 0 {
        return Err(format!(
            "{failed_targets} of {total_targets} target(s) failed"
        ));
    }
    Ok(())
}

async fn run_interactive_loop(
    router: &ProviderRouter,
    targets: &mut [TargetModel],
    system_prompt: &str,
    show_thoughts: bool,
    ctx: &Ctx,
    out: &mut impl Write,
    stderr: &mut impl Write,
) -> Result<(), String> {
    writeln!(
        out,
        "\nInteractive chat ready. Enter a prompt, or type /quit to exit."
    )
    .map_err(|err| err.to_string())?;
    out.flush().map_err(|err| err.to_string())?;

    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let mut line = String::new();

    loop {
        write!(out, "\n> ").map_err(|err| err.to_string())?;
        out.flush().map_err(|err| err.to_string())?;

        line.clear();
        let bytes = reader.read_line(&mut line).map_err(|err| err.to_string())?;
        if bytes == 0 {
            writeln!(out, "\nExiting chat.").map_err(|err| err.to_string())?;
            break;
        }

        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if matches!(trimmed, "/quit" | "/exit") {
            writeln!(out, "Exiting chat.").map_err(|err| err.to_string())?;
            break;
        }

        if let Err(err) = run_single_turn(
            router,
            targets,
            system_prompt,
            trimmed,
            show_thoughts,
            ctx,
            out,
            stderr,
        )
        .await
        {
            let _ = writeln!(stderr, "Turn completed with errors: {err}");
        }
    }

    Ok(())
}

fn build_interaction(system_prompt: &str, history: &[Messages]) -> ModelInteraction {
    let system = (!system_prompt.trim().is_empty()).then(|| system_prompt.to_string());
    ModelInteraction {
        system_prompt: system,
        soul: None,
        tools_shed: ToolDeclarations::default(),
        messages: history.to_vec(),
        chat_template: None,
        tool_choice: None,
    }
}

async fn stream_target_turn(
    router: &ProviderRouter,
    model_id: &ModelId,
    label: &str,
    interaction: ModelInteraction,
    show_thoughts: bool,
    ctx: &Ctx,
    out: &mut impl Write,
) -> Result<StreamSummary, String> {
    let model = router.get_model(model_id).map_err(|err| {
        format!(
            "router could not resolve model '{}': {err}",
            model_id.name()
        )
    })?;

    let started = ctx.clock().now();
    let stream = model
        .stream(interaction, None)
        .map_err(|err| format!("failed to open stream for '{}': {err}", model_id.name()))?;

    writeln!(out, "\n=== {label} [{}] ===", model_id.name()).map_err(|err| err.to_string())?;
    out.flush().map_err(|err| err.to_string())?;

    let (reply_text, usage, thought_chunks) =
        drain_and_print_stream(stream, show_thoughts, out).await?;
    let elapsed_ms = ctx
        .clock()
        .now()
        .saturating_duration_since(started)
        .as_millis();

    Ok(StreamSummary {
        reply_text,
        elapsed_ms,
        usage,
        thought_chunks,
    })
}

async fn drain_and_print_stream(
    mut stream: ModelStreamBox,
    show_thoughts: bool,
    out: &mut impl Write,
) -> Result<(String, Option<UsageReport>, usize), String> {
    let mut reply_text = String::new();
    let mut latest_usage = None;
    let mut thought_chunks = 0usize;
    let mut in_thoughts = false;

    loop {
        let next_item = poll_fn(|cx| match stream.next() {
            Some(Stream::Wait) => {
                let waker = cx.waker().clone();
                let _ = stream.wake_send(Box::new(move || waker.wake()));
                match stream.next() {
                    Some(Stream::Wait) => Poll::Pending,
                    other => Poll::Ready(other),
                }
            }
            other => Poll::Ready(other),
        })
        .await;

        match next_item {
            Some(Stream::Next(Messages::Assistant { content, .. })) => match content {
                ModelOutput::Text(chunk) => {
                    if in_thoughts {
                        writeln!(out).map_err(|err| err.to_string())?;
                        in_thoughts = false;
                    }
                    write!(out, "{}", chunk.content).map_err(|err| err.to_string())?;
                    out.flush().map_err(|err| err.to_string())?;
                    reply_text.push_str(&chunk.content);
                }
                ModelOutput::ThinkingContent { thinking, .. } => {
                    thought_chunks = thought_chunks.saturating_add(1);
                    if show_thoughts {
                        if !in_thoughts {
                            write!(out, "[thought] ").map_err(|err| err.to_string())?;
                            in_thoughts = true;
                        }
                        write!(out, "{thinking}").map_err(|err| err.to_string())?;
                        out.flush().map_err(|err| err.to_string())?;
                    }
                }
                ModelOutput::ToolCall {
                    name, arguments, ..
                } => {
                    if in_thoughts {
                        writeln!(out).map_err(|err| err.to_string())?;
                        in_thoughts = false;
                    }
                    let args_str = arguments.map_or_else(
                        || "{}".to_string(),
                        |map| serde_json::to_string(&map).unwrap_or_else(|_| "{}".to_string()),
                    );
                    write!(out, "\n[tool_call: {name} {args_str}]\n")
                        .map_err(|err| err.to_string())?;
                    out.flush().map_err(|err| err.to_string())?;
                }
                ModelOutput::Image(_) | ModelOutput::Embedding { .. } => {}
            },
            Some(Stream::Pending(ModelState::GeneratingTokens(Some(usage)))) => {
                latest_usage = Some(usage);
            }
            Some(Stream::Pending(ModelState::Finished)) | None => break,
            Some(Stream::Pending(ModelState::Error(err))) => {
                return Err(format!("stream reported error: {err}"));
            }
            Some(_) => {}
        }
    }

    Ok((reply_text, latest_usage, thought_chunks))
}

fn write_turn_summary(out: &mut impl Write, summary: &StreamSummary) -> io::Result<()> {
    let thought_suffix = if summary.thought_chunks > 0 {
        format!(" | thoughts: {} chunks", summary.thought_chunks)
    } else {
        String::new()
    };
    match &summary.usage {
        Some(usage) => writeln!(
            out,
            "\n[latency: {} ms | tokens: input={:.0}, output={:.0}, total={:.0}{thought_suffix}]",
            summary.elapsed_ms, usage.input, usage.output, usage.total_tokens
        )?,
        None => writeln!(
            out,
            "\n[latency: {} ms | tokens: not reported{thought_suffix}]",
            summary.elapsed_ms
        )?,
    }
    out.flush()
}
