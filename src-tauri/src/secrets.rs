use keyring::{Entry, Error as KeyringError};

const SERVICE_NAME: &str = "com.examforge.desktop";
const API_KEY_ACCOUNT: &str = "ai_api_key";

fn api_key_entry() -> Result<Entry, String> {
    Entry::new(SERVICE_NAME, API_KEY_ACCOUNT)
        .map_err(|e| format!("OS keyring unavailable: {}", e))
}

/// Saves or deletes the external AI API key in the OS credential store
/// (Windows Credential Manager, macOS Keychain, or Linux Secret Service).
pub fn save_api_key(api_key: &str) -> Result<(), String> {
    let entry = api_key_entry()?;
    let trimmed = api_key.trim();
    if trimmed.is_empty() {
        return match entry.delete_credential() {
            Ok(()) | Err(KeyringError::NoEntry) => Ok(()),
            Err(e) => Err(format!("Failed to delete API key from OS keyring: {}", e)),
        };
    }
    entry
        .set_password(trimmed)
        .map_err(|e| format!("Failed to store API key in OS keyring: {}", e))
}

/// Reads the external AI API key from the OS credential store.
/// Returns `None` if no key is stored or if the platform keyring is unavailable.
pub fn load_api_key() -> Option<String> {
    let entry = api_key_entry().ok()?;
    match entry.get_password() {
        Ok(secret) if !secret.trim().is_empty() => Some(secret),
        _ => None,
    }
}

/// Masks a secret for safe diagnostic display (e.g., `sk-••••1234`).
#[allow(dead_code)]
pub fn mask_api_key(secret: &str) -> String {
    let trimmed = secret.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() <= 8 {
        return "••••••••".to_string();
    }
    let prefix: String = chars[..3].iter().collect();
    let suffix: String = chars[chars.len() - 4..].iter().collect();
    format!("{}••••{}", prefix, suffix)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_api_keys_safely() {
        assert_eq!(mask_api_key(""), "");
        assert_eq!(mask_api_key("short"), "••••••••");
        assert_eq!(mask_api_key("sk-1234567890abcd"), "sk-••••abcd");
    }
}
