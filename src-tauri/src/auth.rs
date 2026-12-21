use sha2::{Digest, Sha256};
use uuid::Uuid;

/// Generates a random salt and computes SHA-256 hash stored as `salt:hex`.
pub fn hash_password(password: &str) -> String {
    let salt = Uuid::new_v4().simple().to_string();
    let hash = compute_hash(&salt, password);
    format!("{}:{}", salt, hash)
}

/// Verifies a plaintext password against a stored `salt:hex` value using constant-time equality.
pub fn verify_password(password: &str, stored: &str) -> bool {
    let mut parts = stored.splitn(2, ':');
    let Some(salt) = parts.next() else {
        return false;
    };
    let Some(expected_hex) = parts.next() else {
        return false;
    };
    let actual_hex = compute_hash(salt, password);
    if actual_hex.len() != expected_hex.len() {
        return false;
    }
    let mut diff: u8 = 0;
    for (a, b) in actual_hex.bytes().zip(expected_hex.bytes()) {
        diff |= a ^ b;
    }
    diff == 0
}

fn compute_hash(salt: &str, password: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(salt.as_bytes());
    hasher.update(b"::");
    hasher.update(password.as_bytes());
    // Stretch modestly with 1000 rounds to slow offline guessing while keeping zero extra crate deps.
    let mut digest = hasher.finalize();
    for _ in 0..1000 {
        let mut h = Sha256::new();
        h.update(digest);
        h.update(salt.as_bytes());
        digest = h.finalize();
    }
    hex::encode(digest)
}
