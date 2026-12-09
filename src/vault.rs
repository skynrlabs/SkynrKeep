//! The data kept in the vault, and where its file lives.

use crate::starter;
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

pub const FILE_NAME: &str = "skynr-keep.vault";
/// Optional file next to the program that pre-fills a new vault (names and accounts, no passwords).
pub const STARTER_FILE: &str = "skynr-keep-starter.json";

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Account {
    pub id: u64,
    pub category: String,
    pub service: String,
    pub purpose: String,
    pub login: String,
    pub password: String,
    pub recovery: String,
    pub cost: String,
    pub action: String,
    pub notes: String,
    pub linked: Vec<u64>,
}

#[derive(Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(default)]
pub struct StartInfo {
    pub owner_name: String,
    pub for_name: String,
    pub helper: String,
    pub last_updated: String,
    pub first_steps: String,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Vault {
    pub start: StartInfo,
    pub accounts: Vec<Account>,
    pub next_id: u64,
}

impl Vault {
    /// A new vault from the setup form.
    pub fn new_generic(owner: &str, for_name: &str, with_starter: bool) -> Self {
        let mut v = Vault::default();
        if with_starter {
            for (cat, svc, purpose) in starter::STARTER {
                v.next_id += 1;
                v.accounts.push(Account {
                    id: v.next_id,
                    category: (*cat).into(),
                    service: (*svc).into(),
                    purpose: (*purpose).into(),
                    ..Default::default()
                });
            }
        }
        let who = if owner.trim().is_empty() {
            "me"
        } else {
            owner.trim()
        };
        v.start.owner_name = owner.trim().into();
        v.start.for_name = for_name.trim().into();
        v.start.first_steps = format!(
            "1. Get into {who}'s main email first. Most other accounts can be recovered through it.\n\
2. Go through the Accounts list. Each account says whether to keep it running, transfer it, or cancel it.\n\
3. Cancel anything that charges money and isn't needed. The cost on each account shows what it bills."
        );
        v
    }

    pub fn get(&self, id: u64) -> Option<&Account> {
        self.accounts.iter().find(|a| a.id == id)
    }

    pub fn categories(&self) -> Vec<String> {
        let mut c: Vec<String> = self
            .accounts
            .iter()
            .map(|a| a.category.clone())
            .filter(|c| !c.is_empty())
            .collect();
        c.sort();
        c.dedup();
        c
    }

    pub fn title(&self) -> String {
        if self.start.owner_name.is_empty() {
            "If something happens to me".into()
        } else {
            format!("If something happens to {}", self.start.owner_name)
        }
    }
}

pub fn vault_path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
        .join(FILE_NAME)
}

pub fn unix_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Move a vault file that can't be read (and its backup) out of the way, so that
/// creating a new vault never overwrites it. Returns a message for the setup screen.
pub fn set_aside_damaged(vault: &Path) -> std::io::Result<String> {
    let stamp = unix_secs();
    let kept = vault.with_extension(format!("damaged-{stamp}.vault"));
    std::fs::rename(vault, &kept)?;
    let name = |p: &Path| {
        p.file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
    };
    let mut msg = format!(
        "The vault file couldn't be read, so it was kept as {}.",
        name(&kept)
    );
    let bak = vault.with_extension("vault.bak");
    if bak.exists() {
        let kept_bak = vault.with_extension(format!("damaged-{stamp}.vault.bak"));
        if std::fs::rename(&bak, &kept_bak).is_ok() {
            let _ = write!(
                msg,
                " The last backup was kept as {}. To try it, close this program and rename it to {FILE_NAME}.",
                name(&kept_bak)
            );
        }
    }
    Ok(msg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generic_vault_with_and_without_starter() {
        let empty = Vault::new_generic("  Sam ", "Alex", false);
        assert!(empty.accounts.is_empty());
        assert_eq!(empty.start.owner_name, "Sam");
        assert!(empty.start.first_steps.contains("Sam's main email"));

        let v = Vault::new_generic("", "", true);
        assert_eq!(v.accounts.len(), starter::STARTER.len());
        assert_eq!(v.next_id, v.accounts.len() as u64);
        assert!(v.start.first_steps.contains("me's main email"));
        let mut ids: Vec<u64> = v.accounts.iter().map(|a| a.id).collect();
        ids.dedup();
        assert_eq!(ids.len(), v.accounts.len(), "ids must be unique");
    }

    #[test]
    fn old_or_partial_files_still_load() {
        // Missing fields fall back to defaults instead of failing.
        let v: Vault = serde_json::from_str(r#"{"accounts":[{"id":4,"service":"Bank"}]}"#).unwrap();
        assert_eq!(v.accounts[0].service, "Bank");
        assert!(v.accounts[0].linked.is_empty());
        assert_eq!(v.next_id, 0);
    }

    #[test]
    pub fn categories_are_sorted_unique_and_skip_blank() {
        let mut v = Vault::default();
        for c in ["Money", "", "Email", "Money"] {
            v.accounts.push(Account {
                category: c.into(),
                ..Default::default()
            });
        }
        assert_eq!(v.categories(), ["Email", "Money"]);
    }

    #[test]
    fn damaged_vault_is_set_aside_with_its_backup() {
        let dir = std::env::temp_dir().join(format!("skynr-keep-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let vault = dir.join(FILE_NAME);
        std::fs::write(&vault, "not json").unwrap();
        std::fs::write(vault.with_extension("vault.bak"), "backup").unwrap();

        let msg = set_aside_damaged(&vault).unwrap();
        assert!(!vault.exists());
        assert!(!vault.with_extension("vault.bak").exists());
        let names: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert!(names.iter().any(|n| n.starts_with("skynr-keep.damaged-")
            && Path::new(n).extension().is_some_and(|e| e == "vault")));
        assert!(names.iter().any(|n| {
            Path::new(n)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("bak"))
        }));
        assert!(msg.contains("backup"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
