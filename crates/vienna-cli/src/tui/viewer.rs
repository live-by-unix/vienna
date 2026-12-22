use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::ExecutableCommand;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Terminal;
use std::io;

use crate::error::{Result, ViennaError};
use crate::output;

/// Full-screen scrollable text viewer. Scroll with j/k/↑/↓, PgUp/PgDn,
/// Home/End. Press q or Esc to quit.
pub fn run(title: &str, content: &str) -> Result<()> {
    enable_raw_mode().map_err(ViennaError::Io)?;
    let mut stdout = io::stdout();
    stdout
        .execute(EnterAlternateScreen)
        .map_err(ViennaError::Io)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend).map_err(|e| ViennaError::Other(e.to_string()))?;

    let result = viewer_loop(&mut terminal, title, content);

    disable_raw_mode().map_err(ViennaError::Io)?;
    terminal
        .backend_mut()
        .execute(LeaveAlternateScreen)
        .map_err(ViennaError::Io)?;
    terminal.show_cursor().ok();

    result
}

fn wrap_lines(content: &str, width: usize) -> Vec<Line<'static>> {
    let width = width.max(20);
    let mut lines = Vec::new();
    for raw in content.lines() {
        if raw.is_empty() {
            lines.push(Line::from(""));
            continue;
        }
        // naive word wrap
        let mut current = String::new();
        for word in raw.split_whitespace() {
            if current.is_empty() {
                current.push_str(word);
            } else if current.chars().count() + 1 + word.chars().count() > width {
                lines.push(Line::from(std::mem::take(&mut current)));
                current.push_str(word);
            } else {
                current.push(' ');
                current.push_str(word);
            }
        }
        if !current.is_empty() {
            lines.push(Line::from(current));
        }
    }
    lines
}

fn viewer_loop<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    title: &str,
    content: &str,
) -> Result<()> {
    let mut scroll: u16 = 0;
    let colored = output::colors_enabled();

    loop {
        terminal
            .draw(|f| {
                let area = f.area();
                let chunks = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([Constraint::Min(3), Constraint::Length(1)])
                    .split(area);

                let inner_w = chunks[0].width.saturating_sub(2) as usize;
                let mut lines = wrap_lines(content, inner_w);
                // Header line
                let header = Line::from(vec![
                    Span::styled(
                        format!(" {title} "),
                        Style::default()
                            .fg(Color::Cyan)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        "  (j/k scroll · q quit)",
                        Style::default().fg(Color::DarkGray),
                    ),
                ]);
                lines.insert(0, header);
                lines.insert(1, Line::from(""));

                let para = Paragraph::new(lines)
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_style(Style::default().fg(Color::DarkGray)),
                    )
                    .wrap(Wrap { trim: false })
                    .scroll((scroll, 0));
                f.render_widget(para, chunks[0]);

                let footer = Paragraph::new(Line::from(Span::styled(
                    format!(" offset {scroll} "),
                    Style::default().fg(Color::DarkGray),
                )));
                f.render_widget(footer, chunks[1]);
            })
            .map_err(|e| ViennaError::Other(e.to_string()))?;

        if !event::poll(std::time::Duration::from_millis(100)).unwrap_or(false) {
            continue;
        }
        if let Event::Key(key) = event::read().map_err(ViennaError::Io)? {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            let _ = colored;
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                KeyCode::Char('j') | KeyCode::Down => scroll = scroll.saturating_add(1),
                KeyCode::Char('k') | KeyCode::Up => scroll = scroll.saturating_sub(1),
                KeyCode::PageDown => scroll = scroll.saturating_add(10),
                KeyCode::PageUp => scroll = scroll.saturating_sub(10),
                KeyCode::Home => scroll = 0,
                KeyCode::End => scroll = u16::MAX,
                _ => {}
            }
            if scroll == u16::MAX {
                scroll = content.lines().count() as u16;
            }
        }
        if event::poll(std::time::Duration::ZERO).unwrap_or(false) {
            if let Event::Resize(_, _) = event::read().map_err(ViennaError::Io)? {}
        }
    }
}

/// Ensure the terminal is usable for the viewer; returns Err when not a tty.
pub fn ensure_tty() -> Result<Rect> {
    if !std::io::stdout().is_terminal() {
        return Err(ViennaError::Other(
            "--tui requires an interactive terminal".into(),
        ));
    }
    let size = crossterm::terminal::size().map_err(ViennaError::Io)?;
    Ok(Rect::new(0, 0, size.0, size.1))
}

use std::io::IsTerminal;
