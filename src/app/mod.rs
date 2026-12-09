//! The window: setup, unlock, and the main screens.

mod accounts;

use crate::crypto;
use crate::launcher::mark_frame;
use crate::theme::{self, ACCENT, ACCENT_DARK, BORDER, DANGER, MUTED, SURFACE, WARN};
use crate::vault::{
    Account, FILE_NAME, STARTER_FILE, StartInfo, Vault, set_aside_damaged, vault_path,
};
use eframe::egui::{self, Align, Layout, RichText, Vec2};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const AUTO_LOCK: Duration = Duration::from_mins(10);
const ACTIONS: [&str; 6] = [
    "",
    "Keep running",
    "Transfer",
    "Cancel",
    "Close account",
    "Archive only",
];

/// The setup form, pre-filled from the starter file if there is one next to the program.
fn setup_form(vault: &Path) -> SetupForm {
    let mut form = SetupForm {
        starter: true,
        ..Default::default()
    };
    let starter = std::fs::read_to_string(vault.with_file_name(STARTER_FILE))
        .ok()
        .and_then(|s| serde_json::from_str::<Vault>(&s).ok());
    if let Some(v) = starter {
        form.owner.clone_from(&v.start.owner_name);
        form.for_name.clone_from(&v.start.for_name);
        form.imported = Some(v);
    }
    form
}

// ---------- App state ----------

#[derive(Default)]
struct SetupForm {
    owner: String,
    for_name: String,
    pw1: String,
    pw2: String,
    hint: String,
    starter: bool,
    /// Accounts and names read from the starter file, if one was found.
    imported: Option<Vault>,
    /// Shown at the top of the form, e.g. when a damaged vault was set aside.
    notice: String,
    error: String,
}

enum Screen {
    Create(Box<SetupForm>),
    Unlock {
        pw: String,
        hint: String,
        error: String,
    },
    Main,
}

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Instructions,
    Accounts,
}

pub struct App {
    path: PathBuf,
    screen: Screen,
    vault: Vault,
    key: Option<crypto::Key>,
    hint: String,
    /// Working copy of the Instructions tab. Only written to the vault on Save.
    start_draft: StartInfo,
    hint_draft: String,
    tab: Tab,
    search: String,
    selected: Option<u64>,
    draft: Option<Account>,
    draft_is_new: bool,
    /// Error shown under the account form until the next save, cancel or new draft.
    form_error: String,
    show_password: bool,
    confirm_delete: bool,
    status: String,
    status_at: Instant,
    last_activity: Instant,
    change_pw: Option<(String, String, String)>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply(&cc.egui_ctx);
        let path = vault_path();
        let unlock = |hint: String, error: String| Screen::Unlock {
            pw: String::new(),
            hint,
            error,
        };
        let screen = match std::fs::read_to_string(&path) {
            Ok(text) => match serde_json::from_str::<crypto::VaultFile>(&text) {
                Ok(f) => unlock(f.hint, String::new()),
                // There is a file but it isn't a readable vault. Never offer to create
                // a new vault on top of it: move it aside first.
                Err(_) => match set_aside_damaged(&path) {
                    Ok(msg) => Screen::Create(Box::new(SetupForm {
                        notice: msg,
                        ..setup_form(&path)
                    })),
                    Err(e) => unlock(
                        String::new(),
                        format!("The vault file is damaged and couldn't be moved aside: {e}"),
                    ),
                },
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                Screen::Create(Box::new(setup_form(&path)))
            }
            // The file is there but can't be read right now (for example, locked by
            // a sync program). Stay on the unlock screen; each attempt reads it again.
            Err(e) => unlock(String::new(), format!("Can't read {FILE_NAME}: {e}")),
        };
        App {
            path,
            screen,
            vault: Vault::default(),
            key: None,
            hint: String::new(),
            start_draft: StartInfo::default(),
            hint_draft: String::new(),
            tab: Tab::Instructions,
            search: String::new(),
            selected: None,
            draft: None,
            draft_is_new: false,
            form_error: String::new(),
            show_password: false,
            confirm_delete: false,
            status: String::new(),
            status_at: Instant::now(),
            last_activity: Instant::now(),
            change_pw: None,
        }
    }

    fn set_status(&mut self, s: impl Into<String>) {
        self.status = s.into();
        self.status_at = Instant::now();
    }

    fn save(&mut self) {
        let Some(key) = &self.key else { return };
        let result = (|| -> Result<(), String> {
            let json = serde_json::to_vec(&self.vault).map_err(|e| e.to_string())?;
            let file = crypto::encrypt(key, &self.hint, &json)?;
            let text = serde_json::to_string_pretty(&file).map_err(|e| e.to_string())?;
            let tmp = self.path.with_extension("vault.tmp");
            std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
            if self.path.exists() {
                let _ = std::fs::copy(&self.path, self.path.with_extension("vault.bak"));
            }
            std::fs::rename(&tmp, &self.path).map_err(|e| e.to_string())?;
            Ok(())
        })();
        match result {
            Ok(()) => self.set_status("✔ Saved"),
            Err(e) => self.set_status(format!("Could not save: {e}")),
        }
    }

    fn lock(&mut self) {
        self.key = None;
        self.vault = Vault::default();
        self.draft = None;
        self.selected = None;
        self.show_password = false;
        self.confirm_delete = false;
        self.form_error.clear();
        self.change_pw = None;
        self.screen = Screen::Unlock {
            pw: String::new(),
            hint: self.hint.clone(),
            error: String::new(),
        };
    }

    fn open_main(&mut self, key: crypto::Key, vault: Vault, hint: String) {
        self.key = Some(key);
        self.vault = vault;
        self.hint = hint;
        self.discard_instructions();
        self.screen = Screen::Main;
        self.tab = Tab::Instructions;
        self.last_activity = Instant::now();
    }

    fn select(&mut self, id: u64) {
        self.selected = Some(id);
        self.draft = None;
        self.form_error.clear();
        self.show_password = false;
        self.confirm_delete = false;
    }
}

// ---------- UI ----------

impl eframe::App for App {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = root.ctx().clone();
        mark_frame(&ctx);
        if ctx.input(|i| !i.events.is_empty()) {
            self.last_activity = Instant::now();
        }
        if matches!(self.screen, Screen::Main) {
            if self.last_activity.elapsed() > AUTO_LOCK {
                self.lock();
            }
            ctx.request_repaint_after(Duration::from_secs(2));
        }
        match self.screen {
            Screen::Create(_) => self.create_screen(root),
            Screen::Unlock { .. } => self.unlock_screen(root),
            Screen::Main => self.main_screen(root),
        }
    }
}

/// Centered card used by the setup and unlock screens.
fn gate_card(root: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    egui::CentralPanel::default().show(root, |ui| {
        egui::ScrollArea::vertical().id_salt("gate").show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(28.0);
                ui.add(
                    egui::Image::new(egui::include_image!("../../assets/icon.png"))
                        .fit_to_exact_size(Vec2::splat(64.0)),
                );
                ui.add_space(8.0);
                theme::wordmark_centered(ui, 30.0);
                ui.add_space(18.0);
                ui.allocate_ui(Vec2::new(460.0, 0.0), |ui| {
                    theme::card(ui, |ui| {
                        ui.set_width(416.0);
                        ui.with_layout(Layout::top_down(Align::Min), add);
                    });
                });
                ui.add_space(20.0);
            });
        });
    });
}

fn check_new_password(p1: &str, p2: &str) -> Result<(), String> {
    if p1.chars().count() < 8 {
        Err("Use at least 8 characters.".into())
    } else if p1 != p2 {
        Err("The two passwords don't match.".into())
    } else {
        Ok(())
    }
}

impl App {
    fn create_screen(&mut self, root: &mut egui::Ui) {
        let mut create = false;
        if let Screen::Create(f) = &mut self.screen {
            gate_card(root, |ui| {
                ui.label(RichText::new("Set up your vault").size(20.0).strong());
                ui.add_space(2.0);
                theme::label(
                    ui,
                    "Keep your accounts, logins and wishes in one locked file, for the people you trust.",
                );
                if !f.notice.is_empty() {
                    ui.add_space(8.0);
                    theme::notice(ui, &f.notice, WARN);
                }
                ui.add_space(12.0);
                let w = ui.available_width();
                theme::label(ui, "Your name");
                theme::field(ui, &mut f.owner, "e.g. Sam", w, false);
                theme::label(ui, "Who is this for?");
                theme::field(ui, &mut f.for_name, "e.g. Alex, my wife", w, false);
                ui.add_space(6.0);
                theme::label(ui, "Master password");
                theme::field(ui, &mut f.pw1, "At least 8 characters", w, true);
                theme::field(ui, &mut f.pw2, "Type it again", w, true);
                ui.label(RichText::new("If this password is lost, the file can't be opened. There is no way to reset it.").color(WARN).size(13.0));
                ui.add_space(6.0);
                theme::label(
                    ui,
                    "Password hint (shown on the unlock screen, not encrypted)",
                );
                theme::field(
                    ui,
                    &mut f.hint,
                    "e.g. Same as the wifi card in the kitchen drawer",
                    w,
                    false,
                );
                ui.add_space(4.0);
                if let Some(v) = &f.imported {
                    egui::Frame::new()
                        .fill(ACCENT_DARK.gamma_multiply(0.5))
                        .corner_radius(8)
                        .inner_margin(10)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new(format!(
                                    "Found {STARTER_FILE}. Its {} accounts will be added.",
                                    v.accounts.len()
                                ))
                                .color(ACCENT),
                            );
                        });
                } else {
                    ui.checkbox(&mut f.starter, "Start with a list of common accounts");
                }
                ui.add_space(10.0);
                if !f.error.is_empty() {
                    ui.colored_label(DANGER, f.error.as_str());
                }
                if theme::primary_wide(ui, "Create vault", w, 36.0).clicked() {
                    match check_new_password(&f.pw1, &f.pw2) {
                        Ok(()) => create = true,
                        Err(e) => f.error = e,
                    }
                }
            });
        }
        if create {
            let Screen::Create(f) = std::mem::replace(&mut self.screen, Screen::Main) else {
                return;
            };
            match crypto::new_key(&f.pw1) {
                Ok(key) => {
                    let vault = match f.imported.clone() {
                        Some(mut v) => {
                            v.start.owner_name = f.owner.trim().into();
                            v.start.for_name = f.for_name.trim().into();
                            v.next_id = v
                                .next_id
                                .max(v.accounts.iter().map(|a| a.id).max().unwrap_or(0));
                            if v.start.first_steps.is_empty() {
                                v.start.first_steps =
                                    Vault::new_generic(&f.owner, "", false).start.first_steps;
                            }
                            v
                        }
                        None => Vault::new_generic(&f.owner, &f.for_name, f.starter),
                    };
                    self.open_main(key, vault, f.hint.clone());
                    self.save();
                }
                Err(e) => self.screen = Screen::Create(Box::new(SetupForm { error: e, ..*f })),
            }
        }
    }

    fn unlock_screen(&mut self, root: &mut egui::Ui) {
        let mut attempt: Option<String> = None;
        if let Screen::Unlock { pw, hint, error } = &mut self.screen {
            gate_card(root, |ui| {
                ui.label(RichText::new("🔒 Locked").size(20.0).strong());
                ui.add_space(2.0);
                theme::label(ui, "Enter the master password to open.");
                if !hint.is_empty() {
                    ui.add_space(6.0);
                    egui::Frame::new()
                        .fill(theme::FIELD)
                        .corner_radius(8)
                        .inner_margin(10)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new(format!("Hint: {hint}")).color(MUTED));
                        });
                }
                ui.add_space(10.0);
                let w = ui.available_width();
                let resp = theme::field(ui, pw, "Master password", w, true);
                // Put the cursor in the field on open and after a wrong password.
                if !resp.has_focus() && pw.is_empty() {
                    resp.request_focus();
                }
                let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if !error.is_empty() {
                    ui.colored_label(DANGER, error.as_str());
                }
                ui.add_space(6.0);
                if theme::primary_wide(ui, "Open", w, 36.0).clicked() || enter {
                    attempt = Some(pw.clone());
                }
            });
        }
        if let Some(pw) = attempt {
            let result = std::fs::read_to_string(&self.path)
                .map_err(|e| format!("Can't read {FILE_NAME}: {e}"))
                .and_then(|s| {
                    serde_json::from_str::<crypto::VaultFile>(&s)
                        .map_err(|_| "The vault file is damaged.".to_string())
                })
                .and_then(|f| {
                    let hint = f.hint.clone();
                    crypto::decrypt(&f, &pw).map(|(k, pt)| (k, pt, hint))
                })
                .and_then(|(k, pt, hint)| {
                    serde_json::from_slice::<Vault>(&pt)
                        .map(|v| (k, v, hint))
                        .map_err(|_| "The vault file is damaged.".to_string())
                });
            match result {
                Ok((k, v, hint)) => self.open_main(k, v, hint),
                Err(e) => {
                    if let Screen::Unlock { error, pw, .. } = &mut self.screen {
                        *error = e;
                        pw.clear();
                    }
                }
            }
        }
    }

    fn main_screen(&mut self, root: &mut egui::Ui) {
        let mut lock = false;
        egui::Panel::top("top")
            .frame(
                egui::Frame::new()
                    .fill(SURFACE)
                    .inner_margin(egui::Margin::symmetric(16, 10))
                    .stroke(egui::Stroke::new(1.0, BORDER)),
            )
            .show(root, |ui| {
                ui.horizontal(|ui| {
                    ui.add(
                        egui::Image::new(egui::include_image!("../../assets/icon.png"))
                            .fit_to_exact_size(Vec2::splat(26.0)),
                    );
                    theme::wordmark(ui, 20.0);
                    ui.add_space(24.0);
                    let instructions = if self.instructions_unsaved() {
                        "Instructions •"
                    } else {
                        "Instructions"
                    };
                    for (tab, name) in [
                        (Tab::Instructions, instructions),
                        (Tab::Accounts, "Accounts"),
                    ] {
                        let sel = self.tab == tab;
                        let btn = egui::Button::new(RichText::new(name).color(if sel {
                            ACCENT
                        } else {
                            MUTED
                        }))
                        .fill(if sel {
                            ACCENT_DARK.gamma_multiply(0.6)
                        } else {
                            egui::Color32::TRANSPARENT
                        })
                        .stroke(egui::Stroke::NONE)
                        .min_size(Vec2::new(0.0, 30.0));
                        if ui.add(btn).clicked() {
                            self.tab = tab;
                        }
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::secondary(ui, "🔒 Lock").clicked() {
                            lock = true;
                        }
                        if self.status_at.elapsed() < Duration::from_secs(3) {
                            ui.label(RichText::new(&self.status).color(ACCENT).size(13.0));
                        }
                    });
                });
            });
        if lock {
            self.lock();
            return;
        }
        match self.tab {
            Tab::Instructions => self.instructions_tab(root),
            Tab::Accounts => self.accounts_tab(root),
        }
    }

    fn instructions_unsaved(&self) -> bool {
        self.start_draft != self.vault.start || self.hint_draft != self.hint
    }

    /// Reset the Instructions tab's working copy to what's saved.
    fn discard_instructions(&mut self) {
        self.start_draft = self.vault.start.clone();
        self.hint_draft.clone_from(&self.hint);
    }

    fn save_instructions(&mut self) {
        self.vault.start = self.start_draft.clone();
        self.hint.clone_from(&self.hint_draft);
        self.save();
    }

    fn instructions_tab(&mut self, root: &mut egui::Ui) {
        let (mut save, mut discard) = (false, false);
        let unsaved = self.instructions_unsaved();
        egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::BG).inner_margin(24)).show(root, |ui| {
            egui::ScrollArea::vertical().id_salt("start").auto_shrink([false, false]).show(ui, |ui| {
                ui.set_max_width(780.0);
                ui.heading(self.vault.title());
                let for_line = if self.vault.start.for_name.is_empty() {
                    "This vault holds accounts, logins and what to do with each one.".to_string()
                } else {
                    format!("For {}. This vault holds accounts, logins and what to do with each one.", self.vault.start.for_name)
                };
                theme::label(ui, &for_line);
                ui.add_space(14.0);

                let w = ui.available_width() - 44.0;
                theme::card(ui, |ui| {
                    ui.set_width(w);
                    ui.label(RichText::new("First steps").size(17.0).strong());
                    ui.add_space(4.0);
                    theme::multiline(ui, &mut self.start_draft.first_steps, 4, w);
                });
                ui.add_space(12.0);
                theme::card(ui, |ui| {
                    ui.set_width(w);
                    ui.label(RichText::new("Details").size(17.0).strong());
                    ui.add_space(4.0);
                    theme::label(ui, "Someone who can help with the technical side");
                    theme::field(ui, &mut self.start_draft.helper, "Name and phone number", w, false);
                    theme::label(ui, "Last updated");
                    theme::field(ui, &mut self.start_draft.last_updated, "e.g. December 2026", w, false);
                    theme::label(ui, "Password hint on the unlock screen (not encrypted)");
                    theme::field(ui, &mut self.hint_draft, "", w, false);
                });
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.add_enabled_ui(unsaved, |ui| {
                        save = theme::primary(ui, "Save").clicked();
                        discard = theme::secondary(ui, "Discard changes").clicked();
                    });
                    if unsaved {
                        ui.label(RichText::new("Unsaved changes").color(WARN).size(13.0));
                    }
                });
                ui.add_space(16.0);
                theme::card(ui, |ui| {
                    ui.set_width(w);
                    ui.label(RichText::new("Security").size(17.0).strong());
                    ui.add_space(4.0);
                    theme::label(ui, &format!(
                        "{} accounts, encrypted in {} next to this program. It locks itself after 10 minutes without use.",
                        self.vault.accounts.len(),
                        FILE_NAME
                    ));
                    ui.add_space(6.0);
                    self.change_password_ui(ui, w);
                });
                ui.add_space(20.0);
            });
        });
        if save {
            self.save_instructions();
        } else if discard {
            self.discard_instructions();
        }
    }

    fn change_password_ui(&mut self, ui: &mut egui::Ui, w: f32) {
        let mut new_key = None;
        let mut close = false;
        match &mut self.change_pw {
            None => {
                if theme::secondary(ui, "Change master password").clicked() {
                    self.change_pw = Some(Default::default());
                }
            }
            Some((p1, p2, err)) => {
                theme::field(ui, p1, "New master password", w.min(360.0), true);
                theme::field(ui, p2, "Type it again", w.min(360.0), true);
                if !err.is_empty() {
                    ui.colored_label(DANGER, err.as_str());
                }
                ui.horizontal(|ui| {
                    if theme::primary(ui, "Save new password").clicked() {
                        match check_new_password(p1, p2).and_then(|()| crypto::new_key(p1)) {
                            Ok(k) => new_key = Some(k),
                            Err(e) => *err = e,
                        }
                    }
                    if theme::secondary(ui, "Cancel").clicked() {
                        close = true;
                    }
                });
            }
        }
        if let Some(k) = new_key {
            self.key = Some(k);
            self.save();
            self.set_status("✔ Master password changed");
            close = true;
        }
        if close {
            self.change_pw = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_password_rules() {
        assert!(check_new_password("short", "short").is_err());
        assert!(check_new_password("long enough", "long enougj").is_err());
        assert!(check_new_password("long enough", "long enough").is_ok());
        // Counted in characters, not bytes.
        assert!(check_new_password("ééééééé", "ééééééé").is_err());
    }
}
