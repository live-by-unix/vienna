use serde_json::json;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::Duration;

use crate::commands::{confirm, prompt, require_tty};
use crate::config::{Config, EmailProvider};
use crate::credentials;
use crate::credentials::keys;
use crate::error::{Result, ViennaError};
use crate::output;

/// `vienna config` — interactive first-run setup wizard.
pub async fn run(dumpall: bool) -> Result<()> {
    if dumpall {
        let cfg = Config::load()?;
        // Never serialize secrets — Config holds none by design.
        println!("{}", serde_json::to_string_pretty(&cfg).unwrap());
        return Ok(());
    }
    require_tty()?;

    let mut cfg = Config::load()?;
    output::banner();
    println!(
        "\n{}",
        output::styled(output::Style::Muted, "Vienna setup wizard")
    );
    println!(
        "{}",
        output::styled(
            output::Style::Muted,
            "Press Enter to keep a value, 's' to skip a section."
        )
    );

    // ---------- Ollama ----------
    println!(
        "\n{}",
        output::styled(output::Style::Heading, "1 · Ollama (local AI)")
    );
    let url = prompt(
        &format!("Ollama URL (default {})", cfg.ollama_url),
        Some(cfg.ollama_url.as_str()),
    )?;
    if url == "s" {
        // skipped — leave as-is
    } else {
        cfg.ollama_url = url.trim_end_matches('/').to_string();
    }

    match ollama_models(&cfg.ollama_url).await {
        Ok(models) if !models.is_empty() => {
            output::ok(&format!(
                "Ollama reachable — {} model(s) installed",
                models.len()
            ));
            println!("\nAvailable Ollama models:");
            for (i, m) in models.iter().enumerate() {
                println!("  {}. {}", i + 1, m);
            }
            let sel = prompt(
                "Select model number or name",
                Some(if cfg.model.is_empty() { "1" } else { "" }),
            )?;
            let chosen = if let Ok(n) = sel.parse::<usize>() {
                models.get(n.saturating_sub(1)).cloned()
            } else if !sel.is_empty() {
                Some(sel)
            } else {
                None
            };
            if let Some(m) = chosen {
                cfg.model = m;
                output::ok(&format!("Model set: {}", cfg.model));
                if confirm("Run a quick inference test?")? {
                    match ollama_test(&cfg.ollama_url, &cfg.model).await {
                        Ok(()) => output::ok("Inference test passed"),
                        Err(e) => output::warn(&format!("Inference test failed: {e}")),
                    }
                }
            }
        }
        Ok(_) => {
            output::warn("Ollama is reachable but has no models installed.");
            println!("  Install one with:  ollama pull qwen3  (or llama3.1, gemma3, …)");
        }
        Err(e) => {
            output::err(&format!("Cannot reach Ollama at {}: {e}", cfg.ollama_url));
            println!("  Ollama install: https://ollama.com/download");
            println!("  Then start it:    ollama serve");
        }
    }

    // ---------- Firecrawl ----------
    println!(
        "\n{}",
        output::styled(output::Style::Heading, "2 · Firecrawl (web research)")
    );
    println!("  Get an API key at https://firecrawl.dev");
    let fc = prompt("Firecrawl API key (Enter to skip)", None)?;
    if fc.is_empty() || fc == "s" {
        cfg.firecrawl_enabled = false;
        credentials::delete_secret(keys::FIRECRAWL_API_KEY).ok();
        output::info("Firecrawl disabled — 'vienna research' will be unavailable.");
    } else {
        match firecrawl_verify(&fc).await {
            Ok(()) => {
                credentials::set_secret(keys::FIRECRAWL_API_KEY, &fc)?;
                cfg.firecrawl_enabled = true;
                output::ok("Firecrawl key verified and stored in OS keychain");
            }
            Err(e) => {
                output::err(&format!("Firecrawl verification failed: {e}"));
                if confirm("Save the key anyway?")? {
                    credentials::set_secret(keys::FIRECRAWL_API_KEY, &fc)?;
                    cfg.firecrawl_enabled = true;
                } else {
                    cfg.firecrawl_enabled = false;
                }
            }
        }
    }

    // ---------- Email provider ----------
    println!(
        "\n{}",
        output::styled(output::Style::Heading, "3 · Email provider")
    );
    println!("  1. Gmail (Google)");
    println!("  2. Outlook / Microsoft 365");
    println!("  s. Skip email integration");
    let choice = prompt(
        "Choose",
        cfg.email_provider
            .map(|p| p.as_str().to_string())
            .as_deref(),
    )?;
    match choice.as_str() {
        "1" | "gmail" => {
            cfg.email_provider = Some(EmailProvider::Gmail);
            cfg.gmail_enabled = true;
            cfg.outlook_enabled = false;
            setup_google(&mut cfg, &["gmail.readonly"]).await?;
        }
        "2" | "outlook" => {
            cfg.email_provider = Some(EmailProvider::Outlook);
            cfg.outlook_enabled = true;
            cfg.gmail_enabled = false;
            setup_outlook(&mut cfg).await?;
        }
        _ => {
            cfg.email_provider = None;
            cfg.gmail_enabled = false;
            cfg.outlook_enabled = false;
            cfg.calendar_enabled = false; // calendar still configurable below only if google chosen
            output::info("Email integration skipped.");
        }
    }

    // ---------- Google Calendar ----------
    println!(
        "\n{}",
        output::styled(output::Style::Heading, "4 · Google Calendar")
    );
    let want_cal = if cfg.email_provider == Some(EmailProvider::Gmail) {
        confirm("Configure Google Calendar too? (shares Google sign-in)")?
    } else {
        confirm("Configure Google Calendar?")?
    };
    if want_cal {
        let mut scopes = vec![
            "calendar.readonly".to_string(),
            "calendar.events".to_string(),
        ];
        if cfg.gmail_enabled {
            scopes.push("gmail.readonly".to_string());
        }
        setup_google(
            &mut cfg,
            &scopes.iter().map(|s| s.as_str()).collect::<Vec<_>>(),
        )
        .await?;
        cfg.calendar_enabled = true;
        // Calendar selection
        match list_calendars(&cfg).await {
            Ok(cals) if !cals.is_empty() => {
                println!("\nCalendars:");
                for (i, c) in cals.iter().enumerate() {
                    let primary = if c.get("primary").and_then(|v| v.as_bool()).unwrap_or(false) {
                        " (primary)"
                    } else {
                        ""
                    };
                    println!(
                        "  {}. {}{}",
                        i + 1,
                        c.get("summary").and_then(|v| v.as_str()).unwrap_or("?"),
                        primary
                    );
                }
                let sel = prompt("Select calendar number", Some("1"))?;
                if let Ok(n) = sel.parse::<usize>() {
                    if let Some(c) = cals.get(n.saturating_sub(1)) {
                        if let Some(id) = c.get("id").and_then(|v| v.as_str()) {
                            cfg.calendar_id = Some(id.to_string());
                        }
                    }
                }
            }
            Ok(_) => output::warn("No calendars returned — using 'primary'."),
            Err(e) => output::warn(&format!("Could not list calendars: {e}")),
        }
    } else {
        cfg.calendar_enabled = false;
    }

    // ---------- Timezone ----------
    let tz = prompt(
        "Your time zone (e.g. Europe/Vienna, America/New_York)",
        cfg.timezone.as_deref(),
    )?;
    if !tz.is_empty() && tz != "s" {
        cfg.timezone = Some(tz);
    }

    cfg.setup_complete = true;
    cfg.save()?;

    // ---------- Final report ----------
    println!(
        "\n{}",
        output::styled(output::Style::Heading, "Configuration report")
    );
    report(&cfg).await;
    println!(
        "\n{}",
        output::styled(
            output::Style::Muted,
            "Run 'vienna chat' to start talking to your assistant."
        )
    );
    Ok(())
}

async fn report(cfg: &Config) {
    use crate::output::status_line;
    status_line("Ollama", &cfg.ollama_url, !cfg.model.is_empty());
    status_line(
        "Model",
        if cfg.model.is_empty() {
            "not set"
        } else {
            &cfg.model
        },
        !cfg.model.is_empty(),
    );
    status_line(
        "Email",
        cfg.email_provider
            .map(|p| p.as_str())
            .unwrap_or("not configured"),
        cfg.email_provider.is_some(),
    );
    status_line(
        "Calendar",
        if cfg.calendar_enabled {
            "enabled"
        } else {
            "disabled"
        },
        cfg.calendar_enabled,
    );
    status_line(
        "Firecrawl",
        if cfg.firecrawl_enabled {
            "enabled"
        } else {
            "disabled"
        },
        cfg.firecrawl_enabled,
    );
}

// ---------------- helpers ----------------

async fn ollama_models(base: &str) -> Result<Vec<String>> {
    let url = format!("{}/api/tags", base.trim_end_matches('/'));
    let resp = reqwest::Client::new()
        .get(&url)
        .timeout(Duration::from_secs(10))
        .send()
        .await
        .map_err(|e| ViennaError::Network(format!("ollama unreachable: {e}")))?;
    if !resp.status().is_success() {
        return Err(ViennaError::Network(format!(
            "ollama HTTP {}",
            resp.status()
        )));
    }
    let body: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| ViennaError::Network(format!("bad ollama response: {e}")))?;
    let models = body
        .get("models")
        .and_then(|m| m.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|m| m.get("name").and_then(|n| n.as_str()).map(String::from))
                .collect()
        })
        .unwrap_or_default();
    Ok(models)
}

async fn ollama_test(base: &str, model: &str) -> Result<()> {
    let url = format!("{}/api/generate", base.trim_end_matches('/'));
    let resp = reqwest::Client::new()
        .post(&url)
        .json(&json!({"model": model, "prompt": "Say OK", "stream": false, "options": {"num_predict": 4}}))
        .timeout(Duration::from_secs(60))
        .send()
        .await
        .map_err(|e| ViennaError::Network(format!("ollama generate failed: {e}")))?;
    if !resp.status().is_success() {
        return Err(ViennaError::Network(format!(
            "ollama HTTP {}",
            resp.status()
        )));
    }
    Ok(())
}

async fn firecrawl_verify(api_key: &str) -> Result<()> {
    let resp = reqwest::Client::new()
        .post("https://api.firecrawl.dev/v1/search")
        .header("Authorization", format!("Bearer {api_key}"))
        .json(&json!({"query": "vienna", "limit": 1}))
        .timeout(Duration::from_secs(20))
        .send()
        .await
        .map_err(|e| ViennaError::Network(format!("firecrawl unreachable: {e}")))?;
    match resp.status().as_u16() {
        200..=299 => Ok(()),
        401 | 403 => Err(ViennaError::AuthRequired(
            "invalid Firecrawl API key".into(),
        )),
        s => Err(ViennaError::Integration(format!("firecrawl HTTP {s}"))),
    }
}

// ---------------- OAuth ----------------

fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(if bytes[i] == b'+' { b' ' } else { bytes[i] });
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn open_browser(url: &str) {
    #[cfg(target_os = "macos")]
    let cmd = ("open", vec![url]);
    #[cfg(target_os = "windows")]
    let cmd = ("cmd", vec!["/c", "start", "", url]);
    #[cfg(all(unix, not(target_os = "macos")))]
    let cmd = ("xdg-open", vec![url]);
    let _ = std::process::Command::new(cmd.0).args(&cmd.1).spawn();
}

// The oauth_flow above is superseded by the structured implementations below.

/// Google OAuth: returns (refresh_token, scopes_granted).
async fn google_oauth(
    client_id: &str,
    client_secret: &str,
    scopes: &[&str],
) -> Result<(String, Vec<String>)> {
    // Bind callback port first so we can build the auth URL.
    let listener = TcpListener::bind("127.0.0.1:0")
        .map_err(|e| ViennaError::Other(format!("cannot bind OAuth callback port: {e}")))?;
    let port = listener.local_addr()?.port();
    let redirect = format!("http://localhost:{port}/callback");

    let scope_string = scopes.join(" ");
    let auth_url = format!(
        "https://accounts.google.com/o/oauth2/v2/auth?client_id={}&redirect_uri={}\
         &response_type=code&scope={}&access_type=offline&prompt=consent",
        url_encode(client_id),
        url_encode(&redirect),
        url_encode(&scope_string),
    );

    println!("\n  Opening browser for Google sign-in…");
    println!("  If the browser does not open, visit:\n  {auth_url}\n");
    open_browser(&auth_url);

    let code = wait_for_oauth_code(listener, "Google")?;

    // Exchange code for tokens.
    let resp = reqwest::Client::new()
        .post("https://oauth2.googleapis.com/token")
        .form(&[
            ("code", code.as_str()),
            ("client_id", client_id),
            ("client_secret", client_secret),
            ("redirect_uri", redirect.as_str()),
            ("grant_type", "authorization_code"),
        ])
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .map_err(|e| ViennaError::Network(format!("google token exchange failed: {e}")))?;
    let body: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| ViennaError::Network(format!("bad token response: {e}")))?;
    if let Some(err) = body.get("error") {
        return Err(ViennaError::AuthRequired(format!(
            "google token error: {}",
            err.as_str().unwrap_or("unknown")
        )));
    }
    let refresh = body
        .get("refresh_token")
        .and_then(|v| v.as_str())
        .ok_or_else(|| {
            ViennaError::AuthRequired(
                "Google did not return a refresh token — revoke Vienna at \
                 myaccount.google.com/permissions and retry"
                    .into(),
            )
        })?;
    let granted: Vec<String> = body
        .get("scope")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .split_whitespace()
        .map(String::from)
        .collect();
    Ok((refresh.to_string(), granted))
}

/// Generic localhost-callback code waiter shared by Google/Microsoft.
fn wait_for_oauth_code(listener: TcpListener, provider: &str) -> Result<String> {
    listener.set_nonblocking(true).map_err(ViennaError::Io)?;
    let deadline = std::time::Instant::now() + Duration::from_secs(300);
    loop {
        if std::time::Instant::now() > deadline {
            return Err(ViennaError::AuthRequired(format!(
                "{provider} sign-in timed out after 5 minutes"
            )));
        }
        match listener.accept() {
            Ok((mut stream, _)) => {
                let mut buf = [0u8; 16384];
                let n = stream.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let path = req
                    .lines()
                    .next()
                    .and_then(|l| l.split_whitespace().nth(1))
                    .unwrap_or("");
                let query = path.split('?').nth(1).unwrap_or("");
                let params: std::collections::HashMap<String, String> = query
                    .split('&')
                    .filter_map(|kv| {
                        let mut it = kv.splitn(2, '=');
                        Some((url_decode(it.next()?), url_decode(it.next().unwrap_or(""))))
                    })
                    .collect();
                let mut respond = |body: &str| {
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    );
                    let _ = stream.write_all(resp.as_bytes());
                };
                if let Some(code) = params.get("code") {
                    respond("<h2>Vienna</h2><p>Authorization received. You can close this tab and return to the terminal.</p>");
                    return Ok(code.clone());
                }
                if let Some(err) = params.get("error") {
                    respond("<h2>Vienna</h2><p>Authorization failed. Return to the terminal.</p>");
                    return Err(ViennaError::AuthRequired(format!(
                        "{provider} OAuth error: {err}"
                    )));
                }
                respond("<h2>Vienna</h2><p>Waiting for authorization…</p>");
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(e) => return Err(ViennaError::Io(e)),
        }
    }
}

/// Ensure Google OAuth client credentials exist (prompt if missing).
async fn ensure_google_client(cfg: &mut Config) -> Result<(String, String)> {
    if let (Some(id), Some(secret)) = (
        cfg.google_client_id.clone(),
        credentials::get_secret(keys::GOOGLE_CLIENT_SECRET)?,
    ) {
        return Ok((id, secret));
    }
    println!("\n  Google Cloud OAuth client required.");
    println!("  Create one at https://console.cloud.google.com/apis/credentials");
    println!("  (OAuth client ID → Desktop app). Add http://localhost as authorized redirect.");
    let id = prompt("Google OAuth client ID", cfg.google_client_id.as_deref())?;
    let secret = prompt("Google OAuth client secret", None)?;
    if id.is_empty() || secret.is_empty() {
        return Err(ViennaError::AuthRequired(
            "Google OAuth client credentials are required".into(),
        ));
    }
    credentials::set_secret(keys::GOOGLE_CLIENT_SECRET, &secret)?;
    cfg.google_client_id = Some(id.clone());
    Ok((id, secret))
}

/// Run Google sign-in for the requested scopes; store refresh token.
async fn setup_google(cfg: &mut Config, scopes: &[&str]) -> Result<()> {
    let (client_id, client_secret) = ensure_google_client(cfg).await?;
    match google_oauth(&client_id, &client_secret, scopes).await {
        Ok((refresh, granted)) => {
            credentials::set_secret(keys::GOOGLE_REFRESH_TOKEN, &refresh)?;
            output::ok(&format!(
                "Google account connected (scopes: {})",
                granted.join(", ")
            ));
            Ok(())
        }
        Err(e) => {
            output::err(&format!("Google sign-in failed: {e}"));
            Err(e)
        }
    }
}

/// Microsoft / Outlook OAuth via Microsoft identity platform.
async fn setup_outlook(cfg: &mut Config) -> Result<()> {
    if cfg.outlook_client_id.is_none() {
        println!("\n  Microsoft Entra app registration required.");
        println!(
            "  Create one at https://portal.azure.com → Microsoft Entra ID → App registrations."
        );
        println!("  Add a 'Mobile and desktop applications' redirect http://localhost.");
        let id = prompt("Microsoft client ID (Application ID)", None)?;
        if id.is_empty() {
            return Err(ViennaError::AuthRequired(
                "Microsoft client ID is required".into(),
            ));
        }
        cfg.outlook_client_id = Some(id);
        let secret = prompt(
            "Client secret (optional for public-client flow; Enter to skip)",
            None,
        )?;
        if !secret.is_empty() {
            credentials::set_secret(keys::OUTLOOK_CLIENT_SECRET, &secret)?;
        }
    }
    let client_id = cfg.outlook_client_id.clone().unwrap();
    let tenant = if cfg.outlook_tenant.is_empty() {
        "common".to_string()
    } else {
        cfg.outlook_tenant.clone()
    };
    let scopes = "offline_access User.Read Mail.Read Calendars.Read";
    let listener = TcpListener::bind("127.0.0.1:0")
        .map_err(|e| ViennaError::Other(format!("cannot bind OAuth callback port: {e}")))?;
    let port = listener.local_addr()?.port();
    let redirect = format!("http://localhost:{port}/");
    let auth_url = format!(
        "https://login.microsoftonline.com/{tenant}/oauth2/v2.0/authorize?client_id={}\
         &response_type=code&redirect_uri={}&scope={}&response_mode=query",
        url_encode(&client_id),
        url_encode(&redirect),
        url_encode(scopes),
    );
    println!("\n  Opening browser for Microsoft sign-in…");
    println!("  If the browser does not open, visit:\n  {auth_url}\n");
    open_browser(&auth_url);
    let code = wait_for_oauth_code(listener, "Microsoft")?;

    // Public client: no secret needed for desktop flow.
    let mut form = vec![
        ("code".to_string(), code),
        ("client_id".to_string(), client_id),
        ("redirect_uri".to_string(), redirect),
        ("grant_type".to_string(), "authorization_code".to_string()),
        ("scope".to_string(), scopes.to_string()),
    ];
    if let Ok(Some(secret)) = credentials::get_secret(keys::OUTLOOK_CLIENT_SECRET) {
        form.push(("client_secret".to_string(), secret));
    }
    let resp = reqwest::Client::new()
        .post(format!(
            "https://login.microsoftonline.com/{tenant}/oauth2/v2.0/token"
        ))
        .form(&form)
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .map_err(|e| ViennaError::Network(format!("microsoft token exchange failed: {e}")))?;
    let body: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| ViennaError::Network(format!("bad token response: {e}")))?;
    if let Some(err) = body.get("error") {
        return Err(ViennaError::AuthRequired(format!(
            "microsoft token error: {}",
            err.as_str().unwrap_or("unknown")
        )));
    }
    let refresh = body
        .get("refresh_token")
        .and_then(|v| v.as_str())
        .ok_or_else(|| ViennaError::AuthRequired("no refresh token returned".into()))?;
    credentials::set_secret(keys::OUTLOOK_REFRESH_TOKEN, refresh)?;
    output::ok("Microsoft account connected");
    Ok(())
}

/// List Google calendars using the stored refresh token (engine-free REST call
/// kept here only for the wizard; the engine does the same at runtime).
async fn list_calendars(cfg: &Config) -> Result<Vec<serde_json::Value>> {
    let client_id = cfg
        .google_client_id
        .clone()
        .ok_or_else(|| ViennaError::AuthRequired("no google client id".into()))?;
    let client_secret = credentials::get_secret(keys::GOOGLE_CLIENT_SECRET)?
        .ok_or_else(|| ViennaError::AuthRequired("no google client secret".into()))?;
    let refresh = credentials::get_secret(keys::GOOGLE_REFRESH_TOKEN)?
        .ok_or_else(|| ViennaError::AuthRequired("not signed in to Google".into()))?;

    let token_resp = reqwest::Client::new()
        .post("https://oauth2.googleapis.com/token")
        .form(&[
            ("client_id", client_id.as_str()),
            ("client_secret", client_secret.as_str()),
            ("refresh_token", refresh.as_str()),
            ("grant_type", "refresh_token"),
        ])
        .send()
        .await
        .map_err(|e| ViennaError::Network(format!("token refresh failed: {e}")))?;
    let token_body: serde_json::Value = token_resp
        .json()
        .await
        .map_err(|e| ViennaError::Network(format!("bad refresh response: {e}")))?;
    let access = token_body
        .get("access_token")
        .and_then(|v| v.as_str())
        .ok_or_else(|| ViennaError::AuthRequired("could not refresh google token".into()))?;

    let resp = reqwest::Client::new()
        .get("https://www.googleapis.com/calendar/v3/users/me/calendarList")
        .header("Authorization", format!("Bearer {access}"))
        .send()
        .await
        .map_err(|e| ViennaError::Network(format!("calendar list failed: {e}")))?;
    let body: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| ViennaError::Network(format!("bad calendar list: {e}")))?;
    Ok(body
        .get("items")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default())
}
