use serde_json::json;

use crate::cli::VERSION;
use crate::commands::{self, Ctx};
use crate::config::Config;
use crate::credentials;
use crate::credentials::keys;
use crate::database::Database;
use crate::engine::Engine;
use crate::error::{Result, ViennaError};
use crate::output;

/// `vienna status`
pub async fn status() -> Result<()> {
    let cfg = Config::load()?;
    output::heading("Vienna status");
    output::status_line("Version", VERSION, true);
    output::status_line(
        "Model",
        if cfg.model.is_empty() {
            "not configured"
        } else {
            &cfg.model
        },
        !cfg.model.is_empty(),
    );
    output::status_line("Ollama URL", &cfg.ollama_url, true);
    output::status_line(
        "Email",
        cfg.email_provider
            .map(|p| p.as_str())
            .unwrap_or("not configured"),
        cfg.email_provider.is_some(),
    );
    output::status_line(
        "Calendar",
        if cfg.calendar_enabled {
            "enabled"
        } else {
            "disabled"
        },
        cfg.calendar_enabled,
    );
    output::status_line(
        "Firecrawl",
        if cfg.firecrawl_enabled {
            "enabled"
        } else {
            "disabled"
        },
        cfg.firecrawl_enabled,
    );
    output::status_line(
        "Setup",
        if cfg.setup_complete {
            "complete"
        } else {
            "incomplete"
        },
        cfg.setup_complete,
    );

    // Live probes.
    println!(
        "\n{}",
        output::styled(output::Style::Heading, "Live checks")
    );
    match reqwest::Client::new()
        .get(format!("{}/api/tags", cfg.ollama_url.trim_end_matches('/')))
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .await
    {
        Ok(r) if r.status().is_success() => output::ok("Ollama is reachable"),
        Ok(r) => output::err(&format!("Ollama HTTP {}", r.status())),
        Err(e) => output::err(&format!("Ollama unreachable: {e}")),
    }

    match Engine::spawn().await {
        Ok(engine) => match engine.call("ping", json!({})).await {
            Ok(_) => output::ok("Python engine is healthy"),
            Err(e) => output::err(&format!("Engine protocol error: {e}")),
        },
        Err(e) => output::err(&format!("Engine failed to start: {e}")),
    }
    Ok(())
}

/// `vienna models`
pub async fn models() -> Result<()> {
    commands::require_tty()?;
    let mut cfg = Config::load()?;
    let models = fetch_models(&cfg.ollama_url).await?;
    if models.is_empty() {
        println!("No Ollama models installed. Install one with: ollama pull <model>");
        return Ok(());
    }
    println!("\nInstalled Ollama models:\n");
    for (i, m) in models.iter().enumerate() {
        let mark = if *m == cfg.model { " ← current" } else { "" };
        println!("  {}. {}{}", i + 1, m, mark);
    }
    let sel = commands::prompt("Select model number (Enter to keep current)", None)?;
    if let Ok(n) = sel.parse::<usize>() {
        if let Some(m) = models.get(n.saturating_sub(1)) {
            cfg.model = m.clone();
            cfg.save()?;
            output::ok(&format!("Default model set to {m}"));
        }
    }
    Ok(())
}

async fn fetch_models(base: &str) -> Result<Vec<String>> {
    let resp = reqwest::Client::new()
        .get(format!("{}/api/tags", base.trim_end_matches('/')))
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await
        .map_err(|e| ViennaError::Network(format!("ollama unreachable: {e}")))?;
    let body: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| ViennaError::Network(format!("bad ollama response: {e}")))?;
    Ok(body
        .get("models")
        .and_then(|m| m.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|m| m.get("name").and_then(|n| n.as_str()).map(String::from))
                .collect()
        })
        .unwrap_or_default())
}

/// `vienna tasks`
pub async fn tasks(tui: bool, dumpall: bool) -> Result<()> {
    let ctx = Ctx::connect().await?;
    let db_tasks = ctx.db.list_tasks(false)?;

    // Ask engine for AI-suggested follow-ups from recent context.
    let mut all_tasks: Vec<serde_json::Value> = db_tasks
        .iter()
        .map(|t| {
            json!({
                "id": t.id,
                "title": t.title,
                "status": t.status,
                "source": t.source,
                "created_at": t.created_at,
            })
        })
        .collect();

    if let Ok(suggested) = ctx.call("suggest_tasks", json!({"limit": 10})).await {
        if let Some(arr) = suggested.get("tasks").and_then(|v| v.as_array()) {
            for t in arr {
                if let Some(title) = t.get("title").and_then(|v| v.as_str()) {
                    let _ = ctx.db.add_task(title, "agent");
                }
                all_tasks.push(t.clone());
            }
        }
    }

    let result = json!({"tasks": all_tasks});
    if tui {
        let text = commands::result_to_text(&result);
        crate::tui::show_text("Vienna — Tasks", &text)?;
    } else if dumpall {
        println!("{}", serde_json::to_string_pretty(&result).unwrap());
    } else {
        commands::render_result(&result, false);
    }
    ctx.shutdown().await;
    Ok(())
}

/// `vienna calendar`
pub async fn calendar(days: i64, tui: bool, dumpall: bool) -> Result<()> {
    commands::dispatch_simple(
        "calendar_events",
        json!({"days": days}),
        tui,
        dumpall,
        "Vienna — Calendar",
    )
    .await
}

/// `vienna email`
pub async fn email(limit: u32, tui: bool, dumpall: bool) -> Result<()> {
    commands::dispatch_simple(
        "email_summary",
        json!({"limit": limit}),
        tui,
        dumpall,
        "Vienna — Email",
    )
    .await
}

/// `vienna research <query>`
pub async fn research(query: &str, tui: bool, dumpall: bool) -> Result<()> {
    commands::dispatch_simple(
        "research",
        json!({"query": query}),
        tui,
        dumpall,
        "Vienna — Research",
    )
    .await
}

/// `vienna version`
pub fn version() {
    println!("vienna {}", VERSION);
    println!("edition: open-source (BSD-3-Clause)");
    println!("repository: https://github.com/live-by-unix/vienna");
    println!("website: https://live-by-unix.github.io/vienna/");
    #[cfg(debug_assertions)]
    println!("build: debug");
    #[cfg(not(debug_assertions))]
    println!("build: release");
    println!("rustc: {}", rustc_version());
    println!("protocol: JSON-lines v1 (Rust ↔ Python engine)");
}

fn rustc_version() -> String {
    // Best-effort: use the version that built this crate via env at compile time.
    option_env!("VERGEN_RUSTC_VERSION")
        .unwrap_or("bundled")
        .to_string()
}

/// `vienna doctor`
pub async fn doctor() -> Result<()> {
    output::heading("Vienna doctor");
    let mut failures = 0;

    // 1. Config
    match Config::load() {
        Ok(cfg) => {
            output::ok("config.toml loads correctly");
            if cfg.model.is_empty() {
                output::warn("no model selected — run 'vienna models'");
            }
        }
        Err(e) => {
            output::err(&format!("config error: {e}"));
            failures += 1;
        }
    }

    // 2. Database
    match Database::open() {
        Ok(db) => match db.profile_all() {
            Ok(_) => output::ok("SQLite database healthy"),
            Err(e) => {
                output::err(&format!("database query failed: {e}"));
                failures += 1;
            }
        },
        Err(e) => {
            output::err(&format!("cannot open database: {e}"));
            failures += 1;
        }
    }

    // 3. Credential store probe (non-fatal if unavailable)
    match credentials::get_secret(keys::FIRECRAWL_API_KEY) {
        Ok(_) => output::ok("OS credential store accessible"),
        Err(e) => {
            output::warn(&format!("credential store issue: {e}"));
        }
    }

    // 4. Ollama
    let cfg = Config::load()?;
    match reqwest::Client::new()
        .get(format!("{}/api/tags", cfg.ollama_url.trim_end_matches('/')))
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .await
    {
        Ok(r) if r.status().is_success() => {
            output::ok("Ollama reachable");
            if !cfg.model.is_empty() {
                match r.json::<serde_json::Value>().await {
                    Ok(body) => {
                        let names: Vec<&str> = body
                            .get("models")
                            .and_then(|m| m.as_array())
                            .map(|a| {
                                a.iter()
                                    .filter_map(|m| m.get("name").and_then(|n| n.as_str()))
                                    .collect()
                            })
                            .unwrap_or_default();
                        if names.iter().any(|n| *n == cfg.model) {
                            output::ok(&format!("model '{}' is installed", cfg.model));
                        } else {
                            output::warn(&format!(
                                "model '{}' not found in Ollama — run 'ollama pull {}'",
                                cfg.model, cfg.model
                            ));
                        }
                    }
                    Err(_) => output::warn("could not parse Ollama model list"),
                }
            }
        }
        Ok(r) => {
            output::err(&format!("Ollama HTTP {}", r.status()));
            failures += 1;
        }
        Err(e) => {
            output::err(&format!("Ollama unreachable: {e}"));
            println!("  Fix: install from https://ollama.com/download and run 'ollama serve'");
            failures += 1;
        }
    }

    // 5. Engine
    match Engine::spawn().await {
        Ok(engine) => match engine.call("ping", json!({})).await {
            Ok(v) => {
                output::ok("Python engine responded");
                if let Some(v) = v.get("version").and_then(|v| v.as_str()) {
                    output::info(&format!("engine version {v}"));
                }
            }
            Err(e) => {
                output::err(&format!("engine ping failed: {e}"));
                println!("  Fix: reinstall Vienna or set VIENNA_ENGINE_BIN");
                failures += 1;
            }
        },
        Err(e) => {
            output::err(&format!("engine failed to launch: {e}"));
            failures += 1;
        }
    }

    // 6. Network
    match reqwest::Client::new()
        .get("https://api.firecrawl.dev")
        .timeout(std::time::Duration::from_secs(8))
        .send()
        .await
    {
        Ok(_) => output::ok("Outbound network works"),
        Err(e) => {
            output::warn(&format!("network check failed: {e}"));
        }
    }

    println!();
    if failures == 0 {
        output::ok("All checks passed.");
    } else {
        output::err(&format!("{failures} check(s) failed — see fixes above."));
    }
    Ok(())
}

/// `vienna export`
pub async fn export(output_dir: Option<String>) -> Result<()> {
    let db = Database::open()?;
    let data = db.export_all()?;
    let dir = output_dir.unwrap_or_else(|| {
        std::env::current_dir()
            .map(|p| p.join("vienna-export").display().to_string())
            .unwrap_or_else(|_| "vienna-export".into())
    });
    std::fs::create_dir_all(&dir)?;
    let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S");
    let file = format!("{dir}/vienna-export-{stamp}.json");
    std::fs::write(&file, serde_json::to_string_pretty(&data).unwrap())?;
    output::ok(&format!("Exported to {file}"));
    println!("  Contains: profile, tasks, conversation metadata (no secrets, no credentials)");
    Ok(())
}

/// `vienna logout`
pub async fn logout(provider: &str) -> Result<()> {
    commands::require_tty()?;
    let providers: Vec<&str> = match provider {
        "all" => vec!["firecrawl", "google", "outlook"],
        p => vec![Box::leak(p.to_string().into_boxed_str())],
    };
    let mut cfg = Config::load()?;
    for p in providers {
        match p {
            "firecrawl" => {
                credentials::delete_secret(keys::FIRECRAWL_API_KEY)?;
                cfg.firecrawl_enabled = false;
                output::ok("Firecrawl credentials removed");
            }
            "google" => {
                // Best-effort token revocation, then local deletion.
                if let (Some(id), Ok(Some(secret)), Ok(Some(refresh))) = (
                    cfg.google_client_id.clone(),
                    credentials::get_secret(keys::GOOGLE_CLIENT_SECRET),
                    credentials::get_secret(keys::GOOGLE_REFRESH_TOKEN),
                ) {
                    revoke_google(&id, &secret, &refresh).await;
                }
                credentials::delete_secret(keys::GOOGLE_REFRESH_TOKEN)?;
                credentials::delete_secret(keys::GOOGLE_CLIENT_SECRET)?;
                cfg.google_client_id = None;
                cfg.calendar_enabled = false;
                cfg.gmail_enabled = false;
                if cfg.email_provider == Some(crate::config::EmailProvider::Gmail) {
                    cfg.email_provider = None;
                }
                output::ok("Google credentials removed");
            }
            "outlook" => {
                credentials::delete_secret(keys::OUTLOOK_REFRESH_TOKEN)?;
                credentials::delete_secret(keys::OUTLOOK_CLIENT_SECRET)?;
                cfg.outlook_client_id = None;
                cfg.outlook_enabled = false;
                if cfg.email_provider == Some(crate::config::EmailProvider::Outlook) {
                    cfg.email_provider = None;
                }
                output::ok("Outlook credentials removed");
            }
            other => output::warn(&format!("unknown provider '{other}'")),
        }
    }
    cfg.save()?;
    Ok(())
}

async fn revoke_google(client_id: &str, client_secret: &str, refresh: &str) {
    // Exchange refresh for access token, then revoke it.
    let token_resp = reqwest::Client::new()
        .post("https://oauth2.googleapis.com/token")
        .form(&[
            ("client_id", client_id),
            ("client_secret", client_secret),
            ("refresh_token", refresh),
            ("grant_type", "refresh_token"),
        ])
        .send()
        .await;
    if let Ok(resp) = token_resp {
        if let Ok(body) = resp.json::<serde_json::Value>().await {
            if let Some(access) = body.get("access_token").and_then(|v| v.as_str()) {
                let _ = reqwest::Client::new()
                    .post(format!(
                        "https://oauth2.googleapis.com/revoke?token={access}"
                    ))
                    .send()
                    .await;
            }
        }
    }
}
