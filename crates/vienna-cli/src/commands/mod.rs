pub mod briefing;
pub mod chat;
pub mod config;
pub mod info;
pub mod profile;
pub mod update;

pub use chat::dispatch_simple;

use serde_json::{json, Value};

use crate::config::{paths, Config};
use crate::credentials;
use crate::database::Database;
use crate::engine::Engine;
use crate::error::{Result, ViennaError};

/// Everything a command needs: loaded config, open DB, engine handle,
/// and a secrets snapshot for engine calls.
pub struct Ctx {
    pub config: Config,
    pub db: Database,
    pub engine: Engine,
}

impl Ctx {
    /// Spawn engine + load config + open db.
    pub async fn connect() -> Result<Self> {
        let config = Config::load()?;
        let db = Database::open()?;
        let engine = Engine::spawn().await?;
        Ok(Self { config, db, engine })
    }

    /// Collect non-secret config the engine needs.
    fn engine_config(&self) -> Value {
        json!({
            "ollama_url": self.config.ollama_url,
            "model": self.config.model,
            "email_provider": self.config.email_provider.map(|p| p.as_str()),
            "calendar_id": self.config.calendar_id,
            "calendar_enabled": self.config.calendar_enabled,
            "gmail_enabled": self.config.gmail_enabled,
            "outlook_enabled": self.config.outlook_enabled,
            "outlook_tenant": self.config.outlook_tenant,
            "firecrawl_enabled": self.config.firecrawl_enabled,
            "timezone": self.config.timezone,
            "db_path": paths::database_file().display().to_string(),
        })
    }

    /// Collect secrets from the OS keychain for engine calls.
    /// Secrets travel only over the local stdin pipe to the engine process.
    fn engine_secrets(&self) -> Value {
        let get = |k: &str| credentials::get_secret(k).ok().flatten();
        json!({
            "firecrawl_api_key": get(credentials::keys::FIRECRAWL_API_KEY),
            "google_client_secret": get(credentials::keys::GOOGLE_CLIENT_SECRET),
            "google_refresh_token": get(credentials::keys::GOOGLE_REFRESH_TOKEN),
            "google_client_id": self.config.google_client_id,
            "outlook_client_secret": get(credentials::keys::OUTLOOK_CLIENT_SECRET),
            "outlook_refresh_token": get(credentials::keys::OUTLOOK_REFRESH_TOKEN),
            "outlook_client_id": self.config.outlook_client_id,
        })
    }

    /// Call an engine method with config+secrets injected.
    pub async fn call(&self, method: &str, mut params: Value) -> Result<Value> {
        if let Value::Object(ref mut map) = params {
            map.insert("_config".into(), self.engine_config());
            map.insert("_secrets".into(), self.engine_secrets());
        } else {
            params = json!({
                "_params": params,
                "_config": self.engine_config(),
                "_secrets": self.engine_secrets(),
            });
        }
        self.engine.call(method, params).await
    }

    pub async fn shutdown(self) {
        self.engine.shutdown().await;
    }
}

/// Prompt the user on stdin; returns trimmed input or `fallback` on EOF.
pub fn prompt(label: &str, fallback: Option<&str>) -> Result<String> {
    use std::io::Write;
    let suffix = fallback.map(|f| format!(" [{f}]")).unwrap_or_default();
    print!("{label}{suffix}: ");
    std::io::stdout().flush()?;
    let mut line = String::new();
    let n = std::io::stdin().read_line(&mut line)?;
    if n == 0 {
        return Ok(fallback.unwrap_or("").to_string());
    }
    let v = line.trim().to_string();
    if v.is_empty() {
        Ok(fallback.unwrap_or("").to_string())
    } else {
        Ok(v)
    }
}

/// Yes/no prompt. Returns false on EOF.
pub fn confirm(question: &str) -> Result<bool> {
    loop {
        let ans = prompt(&format!("{question} [y/N]"), Some("n"))?;
        match ans.to_lowercase().as_str() {
            "y" | "yes" => return Ok(true),
            "n" | "no" | "" => return Ok(false),
            _ => println!("Please answer y or n."),
        }
    }
}

/// Require an interactive terminal.
pub fn require_tty() -> Result<()> {
    use std::io::IsTerminal;
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        return Err(ViennaError::Other(
            "this command requires an interactive terminal (use --dumpall for scripted output)"
                .into(),
        ));
    }
    Ok(())
}

/// Render a chat/briefing JSON result to the terminal.
/// Handles the standard envelope: {reply|text, sections, sources, tasks}.
pub fn render_result(result: &Value, dumpall: bool) {
    use crate::output;

    if let Some(reply) = result.get("reply").and_then(|v| v.as_str()) {
        println!("{reply}");
    } else if let Some(text) = result.get("text").and_then(|v| v.as_str()) {
        println!("{text}");
    } else {
        // Pretty-print structured result.
        println!(
            "{}",
            serde_json::to_string_pretty(result).unwrap_or_default()
        );
    }

    if let Some(sections) = result.get("sections").and_then(|v| v.as_array()) {
        for s in sections {
            let title = s.get("title").and_then(|v| v.as_str()).unwrap_or("Section");
            output::section(title);
            if let Some(body) = s.get("body").and_then(|v| v.as_str()) {
                println!("{body}");
            } else if let Some(items) = s.get("items").and_then(|v| v.as_array()) {
                for item in items {
                    if let Some(t) = item.as_str() {
                        println!("  • {t}");
                    } else {
                        println!("  • {}", serde_json::to_string(item).unwrap_or_default());
                    }
                }
            }
            if !dumpall {
                // default already prints everything for sections; keep symmetric
            }
        }
    }

    let sources = result
        .get("sources")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    if !sources.is_empty() {
        output::sources("references", &sources);
    }

    if let Some(tasks) = result.get("tasks").and_then(|v| v.as_array()) {
        if !tasks.is_empty() {
            output::section("Suggested follow-ups");
            for t in tasks {
                let title = t
                    .get("title")
                    .and_then(|v| v.as_str())
                    .or_else(|| t.as_str())
                    .unwrap_or("");
                println!("  ☐ {title}");
            }
        }
    }
}

/// Serialize a result for TUI display / --dumpall.
pub fn result_to_text(result: &Value) -> String {
    let mut out = String::new();
    if let Some(reply) = result.get("reply").and_then(|v| v.as_str()) {
        out.push_str(reply);
        out.push_str("\n\n");
    }
    if let Some(sections) = result.get("sections").and_then(|v| v.as_array()) {
        for s in sections {
            let title = s.get("title").and_then(|v| v.as_str()).unwrap_or("Section");
            out.push_str(&format!("── {title} ──\n"));
            if let Some(body) = s.get("body").and_then(|v| v.as_str()) {
                out.push_str(body);
                out.push('\n');
            }
            if let Some(items) = s.get("items").and_then(|v| v.as_array()) {
                for item in items {
                    out.push_str(&format!("  • {}\n", item.as_str().unwrap_or("")));
                }
            }
            out.push('\n');
        }
    }
    let sources = result
        .get("sources")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    if !sources.is_empty() {
        out.push_str("── Sources ──\n");
        for (i, s) in sources.iter().enumerate() {
            let name = s
                .get("title")
                .or_else(|| s.get("name"))
                .and_then(|v| v.as_str())
                .unwrap_or("Untitled");
            let detail = s
                .get("detail")
                .or_else(|| s.get("url"))
                .or_else(|| s.get("from"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            out.push_str(&format!("  {}. {} {}\n", i + 1, name, detail));
        }
    }
    if let Some(tasks) = result.get("tasks").and_then(|v| v.as_array()) {
        if !tasks.is_empty() {
            out.push_str("── Suggested follow-ups ──\n");
            for t in tasks {
                out.push_str(&format!(
                    "  ☐ {}\n",
                    t.get("title")
                        .and_then(|v| v.as_str())
                        .or_else(|| t.as_str())
                        .unwrap_or("")
                ));
            }
        }
    }
    out.trim_end().to_string()
}

/// Print engine result honoring --tui / --dumpall.
pub async fn present(
    ctx: &Ctx,
    method: &str,
    params: Value,
    tui: bool,
    dumpall: bool,
    title: &str,
) -> Result<()> {
    let result = ctx.call(method, params).await?;
    if tui {
        let text = result_to_text(&result);
        crate::tui::show_text(title, &text)?;
    } else if dumpall {
        // Complete machine-readable output, no secrets (engine never returns them).
        println!(
            "{}",
            serde_json::to_string_pretty(&result).unwrap_or_default()
        );
    } else {
        render_result(&result, false);
    }
    Ok(())
}

pub fn data_paths_info() -> String {
    format!(
        "config: {}\ndata:   {}\ndb:     {}",
        paths::config_file().display(),
        paths::data_dir().display(),
        paths::database_file().display()
    )
}
