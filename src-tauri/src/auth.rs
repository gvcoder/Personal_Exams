use crate::models::User;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::Mutex;
use uuid::Uuid;

/// Authenticated session metadata held exclusively in backend memory.
#[derive(Debug, Clone)]
pub struct Session {
    pub user_id: String,
    #[allow(dead_code)]
    pub username: String,
    pub role: String, // "admin" | "user"
    pub must_change_password: bool,
}

impl Session {
    pub fn is_admin(&self) -> bool {
        self.role == "admin"
    }
}

/// Thread-safe in-memory session store enforcing RBAC on every Tauri IPC command.
pub struct SessionStore {
    sessions: Mutex<HashMap<String, Session>>,
}

impl SessionStore {
    pub fn new() -> Self {
        Self {
            sessions: Mutex::new(HashMap::new()),
        }
    }

    pub fn create_session(&self, user: &User) -> String {
        let mut hasher = Sha256::new();
        hasher.update(Uuid::new_v4().as_bytes());
        hasher.update(Uuid::new_v4().as_bytes());
        hasher.update(user.id.as_bytes());
        let token = hex::encode(hasher.finalize());

        let mut map = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
        map.insert(
            token.clone(),
            Session {
                user_id: user.id.clone(),
                username: user.username.clone(),
                role: user.role.clone(),
                must_change_password: user.must_change_password,
            },
        );
        token
    }

    pub fn get_session(&self, token: &str) -> Result<Session, String> {
        let trimmed = token.trim();
        if trimmed.is_empty() {
            return Err("Authentication required. Please sign in.".into());
        }
        let map = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
        map.get(trimmed)
            .cloned()
            .ok_or_else(|| "Session expired or invalid. Please sign in again.".into())
    }

    pub fn get_active_session(&self, token: &str) -> Result<Session, String> {
        let session = self.get_session(token)?;
        if session.must_change_password {
            return Err("Password change required before accessing this feature.".into());
        }
        Ok(session)
    }

    pub fn require_admin(&self, token: &str) -> Result<Session, String> {
        let session = self.get_active_session(token)?;
        if !session.is_admin() {
            return Err("Forbidden: administrator privileges are required.".into());
        }
        Ok(session)
    }

    pub fn require_self_or_admin(&self, token: &str, target_user_id: &str) -> Result<Session, String> {
        let session = self.get_active_session(token)?;
        if !session.is_admin() && session.user_id != target_user_id {
            return Err("Forbidden: you can only access your own records.".into());
        }
        Ok(session)
    }

    pub fn clear_must_change_password(&self, user_id: &str) {
        let mut map = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
        for s in map.values_mut() {
            if s.user_id == user_id {
                s.must_change_password = false;
            }
        }
    }

    pub fn revoke_session(&self, token: &str) {
        let mut map = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
        map.remove(token.trim());
    }

    pub fn revoke_user_sessions(&self, user_id: &str) {
        let mut map = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
        map.retain(|_, s| s.user_id != user_id);
    }
}

/// Hashes a password with Argon2id (PHC string format: `$argon2id$...`).
pub fn hash_password(password: &str) -> String {
    let salt_bytes = Uuid::new_v4();
    let salt = SaltString::encode_b64(salt_bytes.as_bytes())
        .expect("UUID bytes are always valid base64 salt length");
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .expect("Argon2id hashing failed")
        .to_string()
}

/// Returns true when a stored hash uses a legacy format (pre-Argon2id) and should be upgraded on login.
pub fn needs_rehash(stored: &str) -> bool {
    !stored.starts_with("$argon2id$")
}

/// Verifies a plaintext password against an Argon2id PHC hash or legacy `salt:hex` SHA-256 hash.
pub fn verify_password(password: &str, stored: &str) -> bool {
    if stored.starts_with("$argon2") {
        let Ok(parsed) = PasswordHash::new(stored) else {
            return false;
        };
        return Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok();
    }
    verify_legacy_sha256(password, stored)
}

fn verify_legacy_sha256(password: &str, stored: &str) -> bool {
    let mut parts = stored.splitn(2, ':');
    let Some(salt) = parts.next() else {
        return false;
    };
    let Some(expected_hex) = parts.next() else {
        return false;
    };
    let actual_hex = compute_legacy_sha256(salt, password);
    if actual_hex.len() != expected_hex.len() {
        return false;
    }
    let mut diff: u8 = 0;
    for (a, b) in actual_hex.bytes().zip(expected_hex.bytes()) {
        diff |= a ^ b;
    }
    diff == 0
}

fn compute_legacy_sha256(salt: &str, password: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(salt.as_bytes());
    hasher.update(b"::");
    hasher.update(password.as_bytes());
    let mut digest = hasher.finalize();
    for _ in 0..1000 {
        let mut h = Sha256::new();
        h.update(digest);
        h.update(salt.as_bytes());
        digest = h.finalize();
    }
    hex::encode(digest)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mock_user(id: &str, username: &str, role: &str) -> User {
        User {
            id: id.to_string(),
            username: username.to_string(),
            full_name: username.to_string(),
            email: format!("{}@examforge.local", username),
            role: role.to_string(),
            is_active: true,
            must_change_password: false,
            created_at: "2026-01-01T00:00:00Z".to_string(),
        }
    }

    #[test]
    fn password_hash_roundtrip() {
        let h = hash_password("s3cr3t!");
        assert!(h.starts_with("$argon2id$"), "expected argon2id hash, got {}", h);
        assert!(!needs_rehash(&h));
        assert!(verify_password("s3cr3t!", &h));
        assert!(!verify_password("wrong", &h));
        assert!(!verify_password("s3cr3t!", "malformed"));
    }

    #[test]
    fn legacy_sha256_verifies_and_flags_rehash() {
        let salt = "deadbeef1234";
        let legacy = format!("{}:{}", salt, compute_legacy_sha256(salt, "oldpass"));
        assert!(needs_rehash(&legacy));
        assert!(verify_password("oldpass", &legacy));
        assert!(!verify_password("wrongpass", &legacy));
    }

    #[test]
    fn session_store_rbac_guards() {
        let store = SessionStore::new();
        let admin = mock_user("u1", "admin", "admin");
        let alice = mock_user("u2", "alice", "user");

        let admin_tok = store.create_session(&admin);
        let alice_tok = store.create_session(&alice);

        assert!(store.require_admin(&admin_tok).is_ok());
        assert!(store.require_admin(&alice_tok).is_err());
        assert!(store.require_admin("").is_err());
        assert!(store.require_admin("bad-token").is_err());

        assert!(store.require_self_or_admin(&alice_tok, "u2").is_ok());
        assert!(store.require_self_or_admin(&alice_tok, "u1").is_err());
        assert!(store.require_self_or_admin(&admin_tok, "u2").is_ok());

        store.revoke_user_sessions("u2");
        assert!(store.get_session(&alice_tok).is_err());
        assert!(store.get_session(&admin_tok).is_ok());

        store.revoke_session(&admin_tok);
        assert!(store.get_session(&admin_tok).is_err());
    }
}
