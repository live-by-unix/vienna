use serde::{Deserialize, Serialize};

use crate::error::{Result, ViennaError};

pub mod paths {
    use directories::ProjectDirs;
    use std::path::PathBuf;

    /// Platform-specific Vienna data directory (database, engine bundle).
    pub fn data_dir() -> PathBuf {
        if let Ok(dir) = std::env::var("VIENNA_DATA_DIR") {
            return PathBuf::from(dir);
        }
        ProjectDirs::from("dev", "live-by-unix", "vienna")
            .map(|d| d.data_dir().to_path_buf())
            .unwrap_or_else(|| PathBuf::from(".vienna"))
    }

    /// Platform-specific Vienna config directory (config.toml).
    pub fn config_dir() -> PathBuf {
        if let Ok(dir) = std::env::var("VIENNA_CONFIG_DIR") {
            return PathBuf::from(dir);
        }
        ProjectDirs::from("dev", "live-by-unix", "vienna")
            .map(|d| d.config_dir().to_path_buf())
            .unwrap_or_else(|| PathBuf::from(".vienna"))
    }

    pub fn config_file() -> PathBuf {
        config_dir().join("config.toml")
    }

    pub fn database_file() -> PathBuf {
        data_dir().join("vienna.db")
    }

    /// Directory where the Python engine package may be bundled.
    pub fn engine_dir() -> PathBuf {
        data_dir().join("engine")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EmailProvider {
    Gmail,
    Outlook,
}

impl EmailProvider {
    pub fn as_str(&self) -> &'static str {
        match self {
            EmailProvider::Gmail => "gmail",
            EmailProvider::Outlook => "outlook",
        }
    }
}

impl std::fmt::Display for EmailProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Ollama server base URL.
    pub ollama_url: String,
    /// Selected Ollama model tag.
    pub model: String,
    /// Which email provider is configured (exactly one, if any).
    pub email_provider: Option<EmailProvider>,
    /// Google OAuth client ID (not secret; client secret lives in keyring).
    pub google_client_id: Option<String>,
    /// Google Calendar ID to use ("primary" by default).
    pub calendar_id: Option<String>,
    /// Whether Google Calendar integration is enabled.
    pub calendar_enabled: bool,
    /// Whether Gmail API access is enabled (requires Google OAuth).
    pub gmail_enabled: bool,
    /// Whether Outlook/Microsoft Graph is enabled.
    pub outlook_enabled: bool,
    /// Microsoft OAuth client ID (public; secret in keyring).
    pub outlook_client_id: Option<String>,
    /// Microsoft tenant ID ("common" for personal + work accounts).
    pub outlook_tenant: String,
    /// Whether Firecrawl web research is enabled.
    pub firecrawl_enabled: bool,
    /// Whether Vienna has completed first-run setup.
    pub setup_complete: bool,
    /// User's IANA time zone, if known.
    pub timezone: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            ollama_url: "http://localhost:11434".to_string(),
            model: String::new(),
            email_provider: None,
            google_client_id: None,
            calendar_id: None,
            calendar_enabled: false,
            gmail_enabled: false,
            outlook_enabled: false,
            outlook_client_id: None,
            outlook_tenant: "common".to_string(),
            firecrawl_enabled: false,
            setup_complete: false,
            timezone: None,
        }
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        let path = paths::config_file();
        if !path.exists() {
            return Ok(Self::default());
        }
        let text = std::fs::read_to_string(&path)
            .map_err(|e| ViennaError::Config(format!("cannot read {}: {e}", path.display())))?;
        let cfg: Config = toml::from_str(&text)
            .map_err(|e| ViennaError::Config(format!("invalid config.toml: {e}")))?;
        Ok(cfg)
    }

    pub fn save(&self) -> Result<()> {
        let dir = paths::config_dir();
        std::fs::create_dir_all(&dir)?;
        let path = paths::config_file();
        // Serialize manually so we never accidentally write secret fields —
        // Config contains no secret material by design.
        let text = toml::to_string_pretty(self)
            .map_err(|e| ViennaError::Config(format!("cannot serialize config: {e}")))?;
        std::fs::write(&path, text)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
        }
        Ok(())
    }

    /// Names of integrations that are configured and enabled.
    pub fn active_integrations(&self) -> Vec<&'static str> {
        let mut v = Vec::new();
        if self.calendar_enabled {
            v.push("google-calendar");
        }
        match self.email_provider {
            Some(EmailProvider::Gmail) if self.gmail_enabled => v.push("gmail"),
            Some(EmailProvider::Outlook) if self.outlook_enabled => v.push("outlook"),
            _ => {}
        }
        if self.firecrawl_enabled {
            v.push("firecrawl");
        }
        v
    }

    pub fn needs_setup(&self) -> bool {
        self.model.is_empty() || !self.setup_complete
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_minimal() {
        let c = Config::default();
        assert_eq!(c.ollama_url, "http://localhost:11434");
        assert!(c.email_provider.is_none());
        assert!(!c.calendar_enabled);
        assert!(!c.setup_complete);
    }

    #[test]
    fn config_roundtrips_through_toml() {
        let c = Config {
            model: "qwen3:8b".into(),
            calendar_enabled: true,
            email_provider: Some(EmailProvider::Gmail),
            gmail_enabled: true,
            ..Default::default()
        };
        let text = toml::to_string_pretty(&c).unwrap();
        let back: Config = toml::from_str(&text).unwrap();
        assert_eq!(back.model, "qwen3:8b");
        assert_eq!(back.email_provider, Some(EmailProvider::Gmail));
        assert!(back.calendar_enabled);
    }

    #[test]
    fn active_integrations_reflects_flags() {
        let mut c = Config::default();
        assert!(c.active_integrations().is_empty());
        c.firecrawl_enabled = true;
        c.calendar_enabled = true;
        assert_eq!(
            c.active_integrations(),
            vec!["google-calendar", "firecrawl"]
        );
    }
}
