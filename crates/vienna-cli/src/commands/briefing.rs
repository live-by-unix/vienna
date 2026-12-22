use serde_json::json;

use crate::commands::{self, Ctx};
use crate::error::Result;

/// `vienna summarize` — unified personal briefing.
pub async fn run(tui: bool, dumpall: bool) -> Result<()> {
    let ctx = Ctx::connect().await?;
    if ctx.config.model.is_empty() {
        return Err(crate::error::ViennaError::NotConfigured(
            "no Ollama model selected — run 'vienna config'".into(),
        ));
    }
    let result = ctx
        .call(
            "summarize",
            json!({
                "include_email": true,
                "include_calendar": true,
                "include_research": ctx.config.firecrawl_enabled,
                "days_ahead": 3,
            }),
        )
        .await?;

    if tui {
        let text = commands::result_to_text(&result);
        crate::tui::show_text("Vienna — Daily briefing", &text)?;
    } else if dumpall {
        println!("{}", serde_json::to_string_pretty(&result).unwrap());
    } else {
        commands::render_result(&result, false);
    }

    // Persist suggested tasks locally.
    if let Some(tasks) = result.get("tasks").and_then(|v| v.as_array()) {
        for t in tasks {
            let title = t
                .get("title")
                .and_then(|v| v.as_str())
                .or_else(|| t.as_str())
                .unwrap_or("");
            if !title.is_empty() {
                let _ = ctx.db.add_task(title, "briefing");
            }
        }
    }
    ctx.shutdown().await;
    Ok(())
}
