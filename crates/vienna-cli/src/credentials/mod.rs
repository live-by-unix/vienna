use keyring::Entry;

use crate::error::{Result, ViennaError};

/// Service name under which all Vienna secrets are stored in the OS keychain.
const SERVICE: &str = "vienna";

fn entry(account: &str) -> Result<Entry> {
    Entry::new(SERVICE, account)
        .map_err(|e| ViennaError::Other(format!("keyring unavailable: {e}")))
}

/// Store a secret in the OS credential store (Keychain / Credential Manager /
/// Secret Service). Returns an error if no secure store is available.
pub fn set_secret(account: &str, secret: &str) -> Result<()> {
    entry(account)?
        .set_password(secret)
        .map_err(|e| ViennaError::Other(format!("cannot store secret '{account}': {e}")))
}

/// Retrieve a secret. Returns `Ok(None)` when absent.
pub fn get_secret(account: &str) -> Result<Option<String>> {
    match entry(account)?.get_password() {
        Ok(v) => Ok(Some(v)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(ViennaError::Other(format!(
            "cannot read secret '{account}': {e}"
        ))),
    }
}

/// Delete a secret. Succeeds silently if absent.
pub fn delete_secret(account: &str) -> Result<()> {
    match entry(account)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(ViennaError::Other(format!(
            "cannot delete secret '{account}': {e}"
        ))),
    }
}

/// Well-known secret account names.
pub mod keys {
    pub const FIRECRAWL_API_KEY: &str = "firecrawl_api_key";
    pub const GOOGLE_CLIENT_SECRET: &str = "google_client_secret";
    pub const GOOGLE_REFRESH_TOKEN: &str = "google_refresh_token";
    pub const OUTLOOK_CLIENT_SECRET: &str = "outlook_client_secret";
    pub const OUTLOOK_REFRESH_TOKEN: &str = "outlook_refresh_token";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secrets_roundtrip_or_report_unavailable() {
        let account = "vienna_test_secret_do_not_use";
        match set_secret(account, "hunter2") {
            Ok(()) => {
                assert_eq!(get_secret(account).unwrap().as_deref(), Some("hunter2"));
                delete_secret(account).unwrap();
                assert_eq!(get_secret(account).unwrap(), None);
            }
            Err(_) => {
                // No credential store in this environment — acceptable, but the
                // error must be a real error, not a silent success.
            }
        }
    }
}
