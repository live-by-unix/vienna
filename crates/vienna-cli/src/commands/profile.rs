use serde_json::json;

use crate::commands::{self, Ctx};
use crate::config::Config;
use crate::database::Database;
use crate::error::Result;
use crate::output;

/// Canonical profile fields, in display order.
pub const PROFILE_FIELDS: &[(&str, &str)] = &[
    ("name", "Name"),
    ("location", "Location"),
    ("timezone", "Time zone"),
    ("occupation", "Work / study"),
    ("interests", "Interests (comma-separated)"),
    ("hobbies", "Hobbies"),
    ("preferences", "Activity preferences"),
    ("food", "Food preferences / dietary"),
    ("schedule", "Scheduling preferences"),
    ("communication", "Communication preferences"),
    ("notes", "Anything else Vienna should know"),
];

/// `vienna whoareu` — interactive profile editor.
pub async fn run(dumpall: bool, tui: bool) -> Result<()> {
    if dumpall {
        let db = Database::open()?;
        let profile = db.profile_all()?;
        println!("{}", serde_json::to_string_pretty(&profile).unwrap());
        return Ok(());
    }
    commands::require_tty()?;

    loop {
        let db = Database::open()?;
        print_profile(&db)?;
        println!("\n  [e]dit field · [a]dd/edit by name · [d]elete field · [v]iew raw · [x]port · [r]eset · [q]uit");
        let choice = commands::prompt("choice", Some("q"))?;
        match choice.as_str() {
            "q" | "" | "s" => break,
            "e" | "a" => edit_field(&db)?,
            "d" => delete_field(&db)?,
            "v" => {
                let all = db.profile_all()?;
                println!("{}", serde_json::to_string_pretty(&all).unwrap());
            }
            "x" => export_profile(&db)?,
            "r" => {
                if commands::confirm("Delete your entire profile? This cannot be undone")? {
                    db.profile_clear()?;
                    output::ok("Profile cleared.");
                }
            }
            _ => output::warn("Unknown choice."),
        }
    }
    let _ = (tui, Config::load()?);
    Ok(())
}

fn print_profile(db: &Database) -> Result<()> {
    output::heading("Your profile");
    let entries = db.profile_all()?;
    if entries.is_empty() {
        println!("  (empty — Vienna doesn't know anything about you yet)");
        return Ok(());
    }
    for e in entries {
        let label = PROFILE_FIELDS
            .iter()
            .find(|(k, _)| *k == e.key)
            .map(|(_, l)| *l)
            .unwrap_or(&e.key);
        println!(
            "  {:<28} {}",
            output::styled(output::Style::Muted, label),
            e.value
        );
    }
    Ok(())
}

fn edit_field(db: &Database) -> Result<()> {
    println!("\nFields:");
    for (i, (k, label)) in PROFILE_FIELDS.iter().enumerate() {
        println!("  {}. {} ({k})", i + 1, label);
    }
    println!("  c. custom field name");
    let sel = commands::prompt("field", None)?;
    let key = if sel.eq_ignore_ascii_case("c") {
        commands::prompt("field name (snake_case)", None)?
    } else if let Ok(n) = sel.parse::<usize>() {
        PROFILE_FIELDS
            .get(n.saturating_sub(1))
            .map(|(k, _)| k.to_string())
            .ok_or_else(|| crate::error::ViennaError::Other("invalid field".into()))?
    } else {
        sel.trim().to_lowercase().replace(' ', "_")
    };
    if key.is_empty() {
        return Ok(());
    }
    let current = db.profile_get(&key)?.unwrap_or_default();
    let value = commands::prompt(
        &format!(
            "{key}{}",
            if current.is_empty() {
                String::new()
            } else {
                format!(" (current: {current})")
            }
        ),
        if current.is_empty() {
            None
        } else {
            Some(current.as_str())
        },
    )?;
    if value.is_empty() {
        db.profile_delete(&key)?;
        output::info("Field cleared.");
    } else {
        db.profile_set(&key, &value)?;
        output::ok(&format!("Saved {key}."));
    }
    Ok(())
}

fn delete_field(db: &Database) -> Result<()> {
    let entries = db.profile_all()?;
    if entries.is_empty() {
        output::info("Profile is already empty.");
        return Ok(());
    }
    for (i, e) in entries.iter().enumerate() {
        println!("  {}. {}", i + 1, e.key);
    }
    let sel = commands::prompt("field number to delete", None)?;
    if let Ok(n) = sel.parse::<usize>() {
        if let Some(e) = entries.get(n.saturating_sub(1)) {
            db.profile_delete(&e.key)?;
            output::ok(&format!("Deleted {}.", e.key));
        }
    }
    Ok(())
}

fn export_profile(db: &Database) -> Result<()> {
    let entries = db.profile_all()?;
    let path = std::env::current_dir()?.join("vienna-profile.json");
    std::fs::write(&path, serde_json::to_string_pretty(&entries).unwrap())?;
    output::ok(&format!("Profile exported to {}", path.display()));
    Ok(())
}

/// Engine method returning the profile as context text.
pub async fn profile_context(ctx: &Ctx) -> Result<Option<String>> {
    let result = ctx.call("profile", json!({"action": "get"})).await;
    match result {
        Ok(v) => Ok(v.get("profile").and_then(|p| p.as_str()).map(String::from)),
        Err(_) => {
            // Fallback: build from DB directly.
            let entries = ctx.db.profile_all()?;
            if entries.is_empty() {
                return Ok(None);
            }
            let text = entries
                .iter()
                .map(|e| format!("- {}: {}", e.key, e.value))
                .collect::<Vec<_>>()
                .join("\n");
            Ok(Some(text))
        }
    }
}
