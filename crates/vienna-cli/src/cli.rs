use clap::{Parser, Subcommand};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Parser, Debug)]
#[command(
    name = "vienna",
    version,
    about = "Vienna — your life. your data. your AI.",
    long_about = "Vienna is a local-first personal AI agent that lives in your terminal.\n\
                  It connects your email, calendar, profile and web research into one\n\
                  intelligent assistant powered by your local Ollama models."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,

    /// Open an interactive terminal interface for the command.
    #[arg(long, global = true)]
    pub tui: bool,

    /// Print the complete untruncated output (pipe-friendly).
    #[arg(long, global = true)]
    pub dumpall: bool,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Interactive first-run setup and configuration.
    Config,
    /// Chat with your personal AI agent.
    Chat {
        /// Optional first message; otherwise enters interactive chat.
        message: Option<String>,
        /// Conversation to continue.
        #[arg(long)]
        conversation: Option<String>,
    },
    /// Configure your personal profile.
    Whoareu,
    /// Generate a unified personal briefing (email + calendar + priorities).
    Summarize,
    /// Show the state of all configured integrations.
    Status,
    /// List installed Ollama models and change the default.
    Models,
    /// Show locally stored tasks and suggested follow-ups.
    Tasks,
    /// Show calendar events and availability.
    Calendar {
        /// Number of days ahead to show (default 7).
        #[arg(long, default_value_t = 7)]
        days: i64,
    },
    /// Show email summaries and unread messages.
    Email {
        /// Maximum messages to show.
        #[arg(long, default_value_t = 10)]
        limit: u32,
    },
    /// Perform web research using Firecrawl.
    Research {
        /// Research query.
        query: String,
    },
    /// Check for and install Vienna updates.
    Update {
        /// Check only; do not install.
        #[arg(long)]
        check: bool,
    },
    /// Print version and build information.
    Version,
    /// Diagnose Vienna and its integrations.
    Doctor,
    /// Export your data in portable formats.
    Export {
        /// Export destination directory.
        #[arg(long)]
        output: Option<String>,
    },
    /// Revoke or clear stored credentials.
    Logout {
        /// Provider to log out of (firecrawl, google, outlook, all).
        #[arg(long, default_value = "all")]
        provider: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Cli {
        Cli::try_parse_from(std::iter::once("vienna").chain(args.iter().copied())).unwrap()
    }

    #[test]
    fn parses_no_command() {
        let cli = parse(&[]);
        assert!(cli.command.is_none());
    }

    #[test]
    fn parses_chat_with_message() {
        let cli = parse(&["chat", "hello there"]);
        match cli.command {
            Some(Command::Chat { message, .. }) => {
                assert_eq!(message.as_deref(), Some("hello there"))
            }
            _ => panic!("expected chat"),
        }
    }

    #[test]
    fn parses_global_flags() {
        let cli = parse(&["summarize", "--tui", "--dumpall"]);
        assert!(cli.tui && cli.dumpall);
        assert!(matches!(cli.command, Some(Command::Summarize)));
    }

    #[test]
    fn parses_calendar_days() {
        let cli = parse(&["calendar", "--days", "14"]);
        match cli.command {
            Some(Command::Calendar { days }) => assert_eq!(days, 14),
            _ => panic!("expected calendar"),
        }
    }

    #[test]
    fn parses_logout_provider() {
        let cli = parse(&["logout", "--provider", "google"]);
        match cli.command {
            Some(Command::Logout { provider }) => assert_eq!(provider, "google"),
            _ => panic!("expected logout"),
        }
    }
}
