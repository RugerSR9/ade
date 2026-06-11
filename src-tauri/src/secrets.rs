//! Secret storage backed by the OS keychain (Windows Credential Manager).
//! API keys never touch the renderer or the on-disk database.

use crate::error::AppResult;
use keyring::Entry;

const SERVICE: &str = "com.ade.app";

fn entry(account: &str) -> AppResult<Entry> {
    Ok(Entry::new(SERVICE, account)?)
}

pub fn set_secret(account: &str, value: &str) -> AppResult<()> {
    entry(account)?.set_password(value)?;
    Ok(())
}

pub fn get_secret(account: &str) -> AppResult<Option<String>> {
    match entry(account)?.get_password() {
        Ok(v) => Ok(Some(v)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub fn delete_secret(account: &str) -> AppResult<()> {
    match entry(account)?.delete_credential() {
        Ok(()) => Ok(()),
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(e.into()),
    }
}

pub fn has_secret(account: &str) -> bool {
    matches!(get_secret(account), Ok(Some(_)))
}

/// Keychain account name for a provider's API key.
pub fn provider_key_account(provider: &str) -> String {
    format!("apikey:{provider}")
}
