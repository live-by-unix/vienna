use crossterm::style::{Color, Print, ResetColor, SetForegroundColor};
use crossterm::ExecutableCommand;
use std::io::{self, Write};

/// Respects NO_COLOR and non-tty stdout.
pub fn colors_enabled() -> bool {
    if std::env::var_os("NO_COLOR").is_some() {
        return false;
    }
    if std::env::var("TERM").map(|t| t == "dumb").unwrap_or(false) {
        return false;
    }
    std::io::stdout().is_terminal()
}

use std::io::IsTerminal;

#[derive(Debug, Clone, Copy)]
pub enum Style {
    Heading,
    Accent,
    Muted,
    Success,
    Warning,
    Error,
    Source,
    Bold,
}

fn color_for(s: Style) -> Option<Color> {
    if !colors_enabled() {
        return None;
    }
    Some(match s {
        Style::Heading => Color::Cyan,
        Style::Accent => Color::Magenta,
        Style::Muted => Color::DarkGrey,
        Style::Success => Color::Green,
        Style::Warning => Color::Yellow,
        Style::Error => Color::Red,
        Style::Source => Color::Blue,
        Style::Bold => Color::White,
    })
}

pub fn styled(s: Style, text: &str) -> String {
    match color_for(s) {
        Some(c) => format!("\x1b[38;5;{}m{}\x1b[0m", ansi256(c), text),
        None => text.to_string(),
    }
}

fn ansi256(c: Color) -> u8 {
    match c {
        Color::Cyan => 80,
        Color::Magenta => 170,
        Color::DarkGrey => 242,
        Color::Green => 78,
        Color::Yellow => 178,
        Color::Red => 196,
        Color::Blue => 75,
        Color::White => 255,
        _ => 255,
    }
}

pub fn print_stderr(s: Style, text: &str) {
    let mut out = io::stderr();
    if let Some(c) = color_for(s) {
        let _ = write!(out, "\x1b[38;5;{}m", ansi256(c));
    }
    let _ = writeln!(out, "{text}");
    if color_for(s).is_some() {
        let _ = write!(out, "\x1b[0m");
    }
}

/// Write directly to a terminal (bypasses color helpers) — used by ratatui setup.
pub fn raw_set_color(c: Color) {
    let mut out = io::stdout();
    let _ = out.execute(SetForegroundColor(c));
    let _ = out.execute(Print(""));
    let _ = out.execute(ResetColor);
}

pub fn section(title: &str) {
    println!("\n{}", styled(Style::Heading, &format!("── {title} ──")));
}

pub fn heading(title: &str) {
    println!("\n{}", styled(Style::Heading, title));
}

pub fn ok(msg: &str) {
    println!("{} {msg}", styled(Style::Success, "✓"));
}

pub fn warn(msg: &str) {
    println!("{} {msg}", styled(Style::Warning, "!"));
}

pub fn err(msg: &str) {
    println!("{} {msg}", styled(Style::Error, "✗"));
}

pub fn info(msg: &str) {
    println!("{} {msg}", styled(Style::Muted, "·"));
}

pub const BANNER: &str = r#"
  _    _____ _____ _   _ _   _    _
 | |  |_   _| ____| \ | | \ | |  / \
 | |    | | |  _| |  \| |  \| | / _ \
 | |___ | | | |___| |\  | |\  |/ ___ \
 |_____| |_| |_____|_| \_|_| \_/_/   \_\
"#;

pub fn banner() {
    println!("{}", styled(Style::Accent, BANNER));
    println!(
        "{}",
        styled(Style::Muted, "Vienna — Your life. Your data. Your AI.")
    );
}

/// Simple two-column key/value status line.
pub fn status_line(label: &str, value: &str, good: bool) {
    let mark = if good {
        styled(Style::Success, "●")
    } else {
        styled(Style::Warning, "○")
    };
    println!("  {mark} {:<16} {}", styled(Style::Muted, label), value);
}

/// Render a list of source references.
pub fn sources(title: &str, items: &[serde_json::Value]) {
    if items.is_empty() {
        return;
    }
    section(&format!("Sources ({title})"));
    for (i, item) in items.iter().enumerate() {
        let name = item
            .get("title")
            .or_else(|| item.get("name"))
            .and_then(|v| v.as_str())
            .unwrap_or("Untitled");
        let detail = item
            .get("detail")
            .or_else(|| item.get("url"))
            .or_else(|| item.get("from"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        println!(
            "  {}. {} {}",
            i + 1,
            styled(Style::Bold, name),
            styled(Style::Source, detail)
        );
    }
}

/// Truncate to `max` chars on a char boundary, appending ellipsis.
pub fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}
