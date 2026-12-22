use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::ExecutableCommand;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Terminal;
use serde_json::json;
use std::io;
use std::io::IsTerminal;
use std::sync::{Arc, Mutex};

use crate::engine::Engine;
use crate::error::{Result, ViennaError};

struct ChatState {
    transcript: Vec<(String, String)>, // (role, text)
    input: String,
    scroll: u16,
    busy: bool,
    status: String,
}

/// Interactive chat TUI: transcript pane + input box.
/// Enter sends, Esc clears input, Ctrl+C quits.
pub async fn run(engine: Arc<Engine>, conversation_id: Option<String>) -> Result<()> {
    if !std::io::stdout().is_terminal() {
        return Err(ViennaError::Other(
            "--tui requires an interactive terminal".into(),
        ));
    }

    enable_raw_mode().map_err(ViennaError::Io)?;
    let mut stdout = io::stdout();
    stdout
        .execute(EnterAlternateScreen)
        .map_err(ViennaError::Io)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend).map_err(|e| ViennaError::Other(e.to_string()))?;

    let conv_id =
        conversation_id.unwrap_or_else(|| format!("conv-{}", chrono::Utc::now().timestamp()));

    let result = chat_loop(&mut terminal, &engine, &conv_id).await;

    disable_raw_mode().map_err(ViennaError::Io)?;
    terminal
        .backend_mut()
        .execute(LeaveAlternateScreen)
        .map_err(ViennaError::Io)?;
    terminal.show_cursor().ok();

    result
}

async fn chat_loop<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    engine: &Arc<Engine>,
    conv_id: &str,
) -> Result<()> {
    let mut state = ChatState {
        transcript: vec![(
            "assistant".into(),
            "Vienna chat — type a message, Enter to send, Ctrl+C to quit.".into(),
        )],
        input: String::new(),
        scroll: 0,
        busy: false,
        status: String::new(),
    };
    // Shared slot the spawned task writes into.
    let result_slot: Arc<Mutex<Option<Result<String>>>> = Arc::new(Mutex::new(None));

    loop {
        // Draw
        terminal
            .draw(|f| {
                let area = f.area();
                let chunks = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([Constraint::Min(3), Constraint::Length(3)])
                    .split(area);

                let mut lines: Vec<Line> = Vec::new();
                for (role, text) in &state.transcript {
                    let (prefix, color) = match role.as_str() {
                        "user" => ("you", Color::Cyan),
                        "tool" => ("tool", Color::DarkGray),
                        _ => ("vienna", Color::Green),
                    };
                    lines.push(Line::from(vec![Span::styled(
                        format!(" {prefix} "),
                        Style::default().fg(color).add_modifier(Modifier::BOLD),
                    )]));
                    for l in text.lines() {
                        lines.push(Line::from(Span::raw(format!("   {l}"))));
                    }
                    lines.push(Line::from(""));
                }
                if state.busy {
                    lines.push(Line::from(Span::styled(
                        " vienna is thinking…",
                        Style::default().fg(Color::DarkGray),
                    )));
                }
                let transcript = Paragraph::new(lines)
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_style(Style::default().fg(Color::DarkGray))
                            .title(" Vienna "),
                    )
                    .wrap(Wrap { trim: false })
                    .scroll((state.scroll, 0));
                f.render_widget(transcript, chunks[0]);

                let input_text = if state.input.is_empty() {
                    Span::styled(" type a message… ", Style::default().fg(Color::DarkGray))
                } else {
                    Span::raw(format!(" {} ", state.input))
                };
                let input = Paragraph::new(Line::from(input_text)).block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(Color::Cyan))
                        .title(format!(" {} ", state.status)),
                );
                f.render_widget(input, chunks[1]);
            })
            .map_err(|e| ViennaError::Other(e.to_string()))?;

        // Events with a small timeout so async completions are noticed.
        if !event::poll(std::time::Duration::from_millis(80)).unwrap_or(false) {
            // check pending completion
            if let Some(res) = result_slot.lock().unwrap().take() {
                match res {
                    Ok(text) => {
                        state.transcript.push(("assistant".into(), text));
                        state.busy = false;
                        state.status = "ready".into();
                    }
                    Err(e) => {
                        state
                            .transcript
                            .push(("assistant".into(), format!("Error: {e}")));
                        state.busy = false;
                        state.status = "error".into();
                    }
                }
            }
            continue;
        }

        let ev = event::read().map_err(ViennaError::Io)?;
        if let Event::Key(key) = ev {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            match key.code {
                KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    return Ok(());
                }
                KeyCode::Enter => {
                    let msg = state.input.trim().to_string();
                    if msg.is_empty() || state.busy {
                        continue;
                    }
                    state.input.clear();
                    state.transcript.push(("user".into(), msg.clone()));
                    state.busy = true;
                    state.status = "thinking…".into();

                    let engine = engine.clone();
                    let conv = conv_id.to_string();
                    let slot = result_slot.clone();
                    let params = json!({
                        "conversation_id": conv,
                        "message": msg,
                        "persist": true,
                    });
                    tokio::spawn(async move {
                        let res = engine
                            .request_timeout("chat", params, std::time::Duration::from_secs(600))
                            .await
                            .map(|v| {
                                v.get("reply")
                                    .or_else(|| v.get("message"))
                                    .and_then(|r| r.as_str())
                                    .unwrap_or("(empty reply)")
                                    .to_string()
                            });
                        *slot.lock().unwrap() = Some(res);
                    });
                }
                KeyCode::Backspace => {
                    state.input.pop();
                }
                KeyCode::Esc => {
                    state.input.clear();
                }
                KeyCode::Char(c)
                    if !key.modifiers.contains(KeyModifiers::CONTROL)
                        && !key.modifiers.contains(KeyModifiers::ALT) =>
                {
                    state.input.push(c);
                }
                KeyCode::Up => state.scroll = state.scroll.saturating_sub(1),
                KeyCode::Down => state.scroll = state.scroll.saturating_add(1),
                KeyCode::PageUp => state.scroll = state.scroll.saturating_sub(10),
                KeyCode::PageDown => state.scroll = state.scroll.saturating_add(10),
                _ => {}
            }
        }
    }
}
