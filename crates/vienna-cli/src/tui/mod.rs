pub mod chat;
pub mod viewer;

use crate::engine::Engine;
use crate::error::Result;

/// Render arbitrary text output in a scrollable ratatui viewer.
pub fn show_text(title: &str, content: &str) -> Result<()> {
    viewer::run(title, content)
}

/// Run the interactive chat TUI.
pub async fn run_chat(
    engine: std::sync::Arc<Engine>,
    conversation_id: Option<String>,
) -> Result<()> {
    chat::run(engine, conversation_id).await
}
