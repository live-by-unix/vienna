// Utility functions kept for API completeness (export, future commands) may be
// unused in a given build; they are exercised by tests.
#![allow(dead_code)]

mod cli;
mod commands;
mod config;
mod credentials;
mod database;
mod engine;
mod error;
mod output;
mod tui;

use clap::Parser;
use cli::{Cli, Command};

use error::{exit, ViennaError};

#[tokio::main]
async fn main() {
    // Restore default SIGPIPE handling so piping to `head`/`grep -q` exits
    // silently like a normal Unix tool instead of panicking on EPIPE.
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "vienna=warn,engine=warn".into()),
        )
        .with_writer(std::io::stderr)
        .init();

    let cli = Cli::parse();
    let result = dispatch(&cli).await;

    match result {
        Ok(()) => std::process::exit(exit::OK),
        Err(e) => {
            output::print_stderr(output::Style::Error, &format!("vienna: {e}"));
            let code = match &e {
                ViennaError::NotConfigured(_) | ViennaError::AuthRequired(_) => {
                    exit::NOT_CONFIGURED
                }
                ViennaError::Engine(_) | ViennaError::Protocol(_) => exit::ENGINE_FAILURE,
                _ => exit::ERROR,
            };
            std::process::exit(code);
        }
    }
}

async fn dispatch(cli: &Cli) -> error::Result<()> {
    match &cli.command {
        None => commands::chat::run_home(cli).await,
        Some(Command::Config) => commands::config::run(cli.dumpall).await,
        Some(Command::Chat {
            message,
            conversation,
        }) => {
            commands::chat::run(message.clone(), conversation.clone(), cli.tui, cli.dumpall).await
        }
        Some(Command::Whoareu) => commands::profile::run(cli.dumpall, cli.tui).await,
        Some(Command::Summarize) => commands::briefing::run(cli.tui, cli.dumpall).await,
        Some(Command::Status) => commands::info::status().await,
        Some(Command::Models) => commands::info::models().await,
        Some(Command::Tasks) => commands::info::tasks(cli.tui, cli.dumpall).await,
        Some(Command::Calendar { days }) => {
            commands::info::calendar(*days, cli.tui, cli.dumpall).await
        }
        Some(Command::Email { limit }) => commands::info::email(*limit, cli.tui, cli.dumpall).await,
        Some(Command::Research { query }) => {
            commands::info::research(query, cli.tui, cli.dumpall).await
        }
        Some(Command::Update { check }) => commands::update::run(*check).await,
        Some(Command::Version) => {
            commands::info::version();
            Ok(())
        }
        Some(Command::Doctor) => commands::info::doctor().await,
        Some(Command::Export { output }) => commands::info::export(output.clone()).await,
        Some(Command::Logout { provider }) => commands::info::logout(provider).await,
    }
}
