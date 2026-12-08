//! Encryption for the vault file.
//! Key: Argon2id from the master password. Cipher: XChaCha20-Poly1305.

use argon2::{Algorithm, Argon2, Params, Version};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use serde::{Deserialize, Serialize};

pub const FORMAT: &str = "skynr-keep-v1";

/// Argon2id settings: 64 MiB memory, 3 passes, 1 lane.
const M_COST: u32 = 64 * 1024;
const T_COST: u32 = 3;
const P_COST: u32 = 1;

/// What is written to disk. Only `hint` is readable without the password.
#[derive(Serialize, Deserialize)]
pub struct VaultFile {
    pub format: String,
    pub hint: String,
    pub m_cost: u32,
    pub t_cost: u32,
    pub p_cost: u32,
    pub salt: String,
    pub nonce: String,
    pub data: String,
}

pub struct Key {
    bytes: [u8; 32],
    salt: [u8; 16],
}

impl Drop for Key {
    fn drop(&mut self) {
        // Best-effort wipe of the key from memory.
        for b in self.bytes.iter_mut() {
            unsafe { std::ptr::write_volatile(b, 0) };
        }
    }
}

fn random<const N: usize>() -> [u8; N] {
    let mut buf = [0u8; N];
    getrandom::fill(&mut buf).expect("system random number generator failed");
    buf
}

fn derive(password: &str, salt: &[u8], m: u32, t: u32, p: u32) -> Result<[u8; 32], String> {
    let params = Params::new(m, t, p, Some(32)).map_err(|e| e.to_string())?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut out = [0u8; 32];
    argon
        .hash_password_into(password.as_bytes(), salt, &mut out)
        .map_err(|e| e.to_string())?;
    Ok(out)
}

/// Make a new key for a brand-new vault (or a changed master password).
pub fn new_key(password: &str) -> Result<Key, String> {
    let salt = random::<16>();
    let bytes = derive(password, &salt, M_COST, T_COST, P_COST)?;
    Ok(Key { bytes, salt })
}

fn cipher(key: &Key) -> XChaCha20Poly1305 {
    XChaCha20Poly1305::new_from_slice(&key.bytes).expect("32-byte key")
}

pub fn encrypt(key: &Key, hint: &str, plaintext: &[u8]) -> Result<VaultFile, String> {
    let nonce_bytes = random::<24>();
    let nonce = XNonce::try_from(&nonce_bytes[..]).map_err(|_| "bad nonce".to_string())?;
    let ct = cipher(key)
        .encrypt(&nonce, Payload { msg: plaintext, aad: FORMAT.as_bytes() })
        .map_err(|_| "encryption failed".to_string())?;
    Ok(VaultFile {
        format: FORMAT.into(),
        hint: hint.into(),
        m_cost: M_COST,
        t_cost: T_COST,
        p_cost: P_COST,
        salt: B64.encode(key.salt),
        nonce: B64.encode(nonce_bytes),
        data: B64.encode(ct),
    })
}

/// Unlock a vault file. Returns the key (kept for saving) and the plaintext.
pub fn decrypt(file: &VaultFile, password: &str) -> Result<(Key, Vec<u8>), String> {
    if file.format != FORMAT {
        return Err("This file isn't a Skynr Keep vault.".into());
    }
    let salt_v = B64.decode(&file.salt).map_err(|_| "File is damaged (salt).")?;
    let nonce_v = B64.decode(&file.nonce).map_err(|_| "File is damaged (nonce).")?;
    let ct = B64.decode(&file.data).map_err(|_| "File is damaged (data).")?;
    let salt: [u8; 16] = salt_v.try_into().map_err(|_| "File is damaged (salt).")?;
    let bytes = derive(password, &salt, file.m_cost, file.t_cost, file.p_cost)?;
    let key = Key { bytes, salt };
    let nonce = XNonce::try_from(&nonce_v[..]).map_err(|_| "File is damaged (nonce).")?;
    let pt = cipher(&key)
        .decrypt(&nonce, Payload { msg: &ct, aad: FORMAT.as_bytes() })
        .map_err(|_| "Wrong password.".to_string())?;
    Ok((key, pt))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_wrong_password() {
        let key = new_key("correct horse").unwrap();
        let f = encrypt(&key, "hint", b"secret data").unwrap();
        let (_, pt) = decrypt(&f, "correct horse").unwrap();
        assert_eq!(pt, b"secret data");
        assert_eq!(decrypt(&f, "wrong").err().unwrap(), "Wrong password.");
        // Tampering is detected.
        let mut bad = f;
        let mut ct = B64.decode(&bad.data).unwrap();
        ct[0] ^= 1;
        bad.data = B64.encode(ct);
        assert!(decrypt(&bad, "correct horse").is_err());
    }
}
