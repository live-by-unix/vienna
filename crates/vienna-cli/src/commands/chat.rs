use serde_json::json;

use crate::cli::{Cli, Command};
use crate::commands::{self, Ctx};
use crate::config::Config;
use crate::database::Database;
use crate::error::{Result, ViennaError};
use crate::output;

/// `vienna chat` — one-shot message or interactive REPL.
pub async fn run(
    message: Option<String>,
    conversation: Option<String>,
    tui: bool,
    dumpall: bool,
) -> Result<()> {
    let ctx = Ctx::connect().await?;
    if ctx.config.model.is_empty() {
        return Err(ViennaError::NotConfigured(
            "no Ollama model selected — run 'vienna config' or 'vienna models'".into(),
        ));
    }

    let conv_id =
        conversation.unwrap_or_else(|| format!("conv-{}", chrono::Utc::now().timestamp()));

    // Single-shot mode.
    if let Some(msg) = message {
        let result = ctx
            .call(
                "chat",
                json!({
                    "conversation_id": conv_id,
                    "message": msg.clone(),
                    "persist": true,
                }),
            )
            .await?;
        if tui {
            let text = commands::result_to_text(&result);
            crate::tui::show_text("Vienna", &text)?;
        } else if dumpall {
            println!("{}", serde_json::to_string_pretty(&result).unwrap());
        } else {
            commands::render_result(&result, false);
        }
        persist_exchange(&ctx, &conv_id, &msg, &result).await;
        ctx.shutdown().await;
        return Ok(());
    }

    // TUI mode.
    if tui {
        let engine = std::sync::Arc::new(ctx.engine);
        let _ = ctx.db; // keep db alive for the session
        let res = crate::tui::run_chat(engine.clone(), Some(conv_id)).await;
        // Engine shuts down when the last Arc drops at end of scope.
        drop(engine);
        return res;
    }

    // Interactive line REPL.
    commands::require_tty()?;
    println!(
        "{}",
        output::styled(
            output::Style::Muted,
            "Vienna chat — type a message, 'exit' to quit."
        )
    );
    loop {
        let msg = commands::prompt("you", None)?;
        if msg.is_empty() {
            continue;
        }
        if msg == "exit" || msg == "quit" {
            break;
        }
        if msg == "/new" {
            println!("(conversation persists in the local database)");
            continue;
        }
        let result = ctx
            .call(
                "chat",
                json!({
                    "conversation_id": conv_id,
                    "message": msg.clone(),
                    "persist": true,
                }),
            )
            .await;
        match result {
            Ok(r) => {
                commands::render_result(&r, false);
                persist_exchange(&ctx, &conv_id, &msg, &r).await;
            }
            Err(e) => output::err(&format!("{e}")),
        }
    }
    ctx.shutdown().await;
    Ok(())
}

/// Persist the exchange into SQLite via the engine (keeps DB writes in one place).
async fn persist_exchange(ctx: &Ctx, conv_id: &str, user_msg: &str, result: &serde_json::Value) {
    let reply = result
        .get("reply")
        .or_else(|| result.get("message"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let title = user_msg.chars().take(60).collect::<String>();
    let _ = ctx.db.create_conversation(conv_id, &title);
    let _ = ctx.db.append_message(conv_id, "user", user_msg);
    if !reply.is_empty() {
        let _ = ctx.db.append_message(conv_id, "assistant", reply);
    }
}

/// `vienna` with no subcommand: banner + status + chat REPL.
pub async fn run_home(cli: &Cli) -> Result<()> {
    let config = Config::load()?;
    output::banner();
    println!(
        "{}",
        output::styled(output::Style::Muted, "Vienna — Your personal AI")
    );

    // Fast local status (no engine needed for the banner).
    output::status_line(
        "Local model",
        if config.model.is_empty() {
            "not configured"
        } else {
            &config.model
        },
        !config.model.is_empty(),
    );
    match ollama_ping(&config.ollama_url).await {
        Ok(()) => output::status_line("Ollama", "connected", true),
        Err(_) => output::status_line("Ollama", "unreachable", false),
    }
    let db = Database::open()?;
    let _ = db;

    if config.needs_setup() {
        println!(
            "\n{}",
            output::styled(
                output::Style::Warning,
                "First run? Type 'config' — or press Enter to start setup."
            )
        );
        let answer = commands::prompt("Start setup now? [Y/n]", Some("y"))?;
        if !matches!(answer.to_lowercase().as_str(), "n" | "no") {
            return commands::config::run(false).await;
        }
        println!("\nRun 'vienna config' anytime to finish setup.\n");
        return Ok(());
    }

    // Show a short greeting + upcoming events if available.
    if let Ok(ctx) = Ctx::connect().await {
        if let Ok(summary) = ctx.call("briefing_preview", json!({})).await {
            if let Some(text) = summary.get("greeting").and_then(|v| v.as_str()) {
                println!("\n{text}");
            }
        }
        ctx.shutdown().await;
    }

    println!(
        "\n{}",
        output::styled(
            output::Style::Muted,
            "What can I help you with? (Enter a message, or 'exit')"
        )
    );
    // Delegate to the REPL.
    Box::pin(run(None, None, cli.tui, cli.dumpall)).await
}

async fn ollama_ping(base: &str) -> Result<()> {
    let resp = reqwest::Client::new()
        .get(format!("{}/api/tags", base.trim_end_matches('/')))
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .await
        .map_err(|e| ViennaError::Network(e.to_string()))?;
    if resp.status().is_success() {
        Ok(())
    } else {
        Err(ViennaError::Network(format!("HTTP {}", resp.status())))
    }
}

/// Dispatch helper used by main for engine-backed commands.
pub async fn dispatch_simple(
    method: &str,
    params: serde_json::Value,
    tui: bool,
    dumpall: bool,
    title: &str,
) -> Result<()> {
    let ctx = Ctx::connect().await?;
    let r = commands::present(&ctx, method, params, tui, dumpall, title).await;
    ctx.shutdown().await;
    r
}

#[allow(dead_code)]
fn _unused(_: Command) {}
