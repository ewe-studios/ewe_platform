//! Command Line Interface (CLI) for `answerme-agent`.
//!
//! Provides two entry points that drive the same `AgentSession`:
//! * `ask "<question>"` sends one question, prints the answer, and exits.
//! * `agent` starts an interactive Read-Eval-Print Loop (REPL) session.

use clap::{Parser, Subcommand};
use foundation_ai::agentic::{AgentSession, AgenticError, Answer};
use foundation_ai::harness::RouterPreset;
use foundation_core::valtron::{block_on_future, valtron};
use foundation_errstacks::ErrorTrace;
use foundation_repl::{Repl, ReplTheme};

/// Concrete session type backed by in-memory stores.
type Session = AgentSession;

#[derive(Parser)]
#[command(name = "answerme-agent", about = "Local Gemma agent over llama.cpp")]
struct Cli {
    /// Defaults to `agent` so a bare invocation opens the REPL.
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Send a single question, print the answer, and exit.
    Ask {
        /// The question as one quoted argument.
        question: String,
    },
    /// Start the interactive REPL.
    Agent,
}

/// Run the `answerme-agent` command-line process.
#[valtron(tracing = "info", tracing_targets = true, tracing_names = true)]
pub fn run_main() {
    let cli = Cli::parse();
    let session = match block_on_future(build_session()) {
        Ok(session) => session,
        Err(e) => {
            tracing::error!("building the agent session failed: {e}");
            std::process::exit(1);
        }
    };

    let turn_ok = match cli.command.unwrap_or(Command::Agent) {
        Command::Ask { question } => run_ask(&session, question),
        Command::Agent => {
            run_repl(&session);
            true
        }
    };

    // Persist the session log before exit, even after a failed turn.
    let ended = block_on_future(session.end());
    if let Err(e) = &ended {
        tracing::error!("ending the session failed: {e}");
    }
    if !turn_ok || ended.is_err() {
        std::process::exit(1);
    }
}

/// Build the `llama.cpp`-backed agent session shared by both commands.
async fn build_session() -> Result<Session, ErrorTrace<AgenticError>> {
    let ctx = foundation_context::Ctx::host();
    let preset = RouterPreset::huggingface_cpu("unsloth/gemma-4-E2B-it-GGUF", None, ctx.clone())?;
    AgentSession::builder(preset, ctx)
        .with_system_prompt("You are a helpful assistant. Be concise and direct.")
        .build()
        .await
}

/// Run one turn and print the reply on stdout.
fn run_ask(session: &Session, question: String) -> bool {
    tracing::trace!("ask: sending question to model: {question}");

    match block_on_future(session.ask(question)) {
        Ok(Answer::Complete(text)) => {
            println!("{}", or_no_response(&text));
            true
        }
        Ok(Answer::Failed {
            partial_text,
            error,
            ..
        }) => {
            if !partial_text.is_empty() {
                println!("{partial_text}");
            }
            tracing::error!("ask turn failed: {error}");
            false
        }
        Err(e) => {
            tracing::error!("ask turn could not start: {e}");
            false
        }
    }
}

/// Drive the interactive REPL loop, one turn per line of input.
fn run_repl(session: &Session) {
    let repl = Repl::builder()
        .prompt("| ")
        .continuation_prompt("|... ")
        .banner("answerme-agent — local Gemma session\nType /help for commands, /exit to quit.")
        .goodbye("Goodbye!")
        .theme(ReplTheme::from_env("ANSWERME_THEME"))
        .ctx(foundation_context::Ctx::host())
        .build();

    repl.register_command("status", |_| "agent: running (gemma-4-E2B-it)".into());

    for input in repl.messages() {
        if input.trim().is_empty() {
            continue;
        }

        tracing::trace!("agent: sending message to model: {input}");

        let thinking = repl.animation("thinking");
        let outcome = block_on_future(session.ask(input));
        thinking.finish();

        match outcome {
            Ok(Answer::Complete(text)) => repl.reply(or_no_response(&text)),
            Ok(Answer::Failed {
                partial_text,
                error,
                ..
            }) => {
                if !partial_text.is_empty() {
                    repl.reply(partial_text);
                }
                repl.report_error(format!("error: {error}"));
            }
            Err(e) => repl.report_error(format!("error: {e}")),
        }
    }
}

/// Return the reply text, or a placeholder when the model output is empty.
fn or_no_response(text: &str) -> String {
    if text.is_empty() {
        "(no response)".into()
    } else {
        text.to_string()
    }
}
