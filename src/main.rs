#![cfg_attr(windows, windows_subsystem = "windows")] // no console window on Windows

mod crypto;
mod starter;
mod theme;

use eframe::egui::{self, Align, Layout, RichText, Vec2};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use theme::{ACCENT, ACCENT_DARK, BORDER, DANGER, MUTED, SURFACE, TEXT, WARN};

const FILE_NAME: &str = "skynr-keep.vault";
/// Optional file next to the program that pre-fills a new vault (names and accounts, no passwords).
const STARTER_FILE: &str = "skynr-keep-starter.json";
const AUTO_LOCK: Duration = Duration::from_secs(10 * 60);
const ACTIONS: [&str; 6] = ["", "Keep running", "Transfer", "Cancel", "Close account", "Archive only"];

// ---------- Data ----------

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

#[derive(Serialize, Deserialize, Clone, Default)]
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
    fn new_generic(owner: &str, for_name: &str, with_starter: bool) -> Self {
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
        let who = if owner.trim().is_empty() { "me" } else { owner.trim() };
        v.start.owner_name = owner.trim().into();
        v.start.for_name = for_name.trim().into();
        v.start.first_steps = format!(
            "1. Get into {who}'s main email first. Most other accounts can be recovered through it.\n\
2. Go through the Accounts list. Each account says whether to keep it running, transfer it, or cancel it.\n\
3. Cancel anything that charges money and isn't needed. The cost on each account shows what it bills."
        );
        v
    }

    fn get(&self, id: u64) -> Option<&Account> {
        self.accounts.iter().find(|a| a.id == id)
    }

    fn categories(&self) -> Vec<String> {
        let mut c: Vec<String> = self.accounts.iter().map(|a| a.category.clone()).filter(|c| !c.is_empty()).collect();
        c.sort();
        c.dedup();
        c
    }

    fn title(&self) -> String {
        if self.start.owner_name.is_empty() {
            "If something happens to me".into()
        } else {
            format!("If something happens to {}", self.start.owner_name)
        }
    }
}

fn vault_path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
        .join(FILE_NAME)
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
    error: String,
}

enum Screen {
    Create(SetupForm),
    Unlock { pw: String, hint: String, error: String },
    Main,
}

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Start,
    Accounts,
}

struct App {
    path: PathBuf,
    screen: Screen,
    vault: Vault,
    key: Option<crypto::Key>,
    hint: String,
    tab: Tab,
    search: String,
    selected: Option<u64>,
    draft: Option<Account>,
    draft_is_new: bool,
    show_password: bool,
    confirm_delete: bool,
    status: String,
    status_at: Instant,
    last_activity: Instant,
    change_pw: Option<(String, String, String)>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply(&cc.egui_ctx);
        let path = vault_path();
        let screen = match std::fs::read_to_string(&path).ok().and_then(|s| serde_json::from_str::<crypto::VaultFile>(&s).ok()) {
            Some(f) => Screen::Unlock { pw: String::new(), hint: f.hint, error: String::new() },
            None => {
                let mut form = SetupForm { starter: true, ..Default::default() };
                let starter_path = path.with_file_name(STARTER_FILE);
                if let Some(v) = std::fs::read_to_string(&starter_path).ok().and_then(|s| serde_json::from_str::<Vault>(&s).ok()) {
                    form.owner = v.start.owner_name.clone();
                    form.for_name = v.start.for_name.clone();
                    form.imported = Some(v);
                }
                Screen::Create(form)
            }
        };
        App {
            path,
            screen,
            vault: Vault::default(),
            key: None,
            hint: String::new(),
            tab: Tab::Start,
            search: String::new(),
            selected: None,
            draft: None,
            draft_is_new: false,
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
        self.change_pw = None;
        self.screen = Screen::Unlock { pw: String::new(), hint: self.hint.clone(), error: String::new() };
    }

    fn open_main(&mut self, key: crypto::Key, vault: Vault, hint: String) {
        self.key = Some(key);
        self.vault = vault;
        self.hint = hint;
        self.screen = Screen::Main;
        self.tab = Tab::Start;
        self.last_activity = Instant::now();
    }

    fn select(&mut self, id: u64) {
        self.selected = Some(id);
        self.draft = None;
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
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(28.0);
                ui.add(egui::Image::new(egui::include_image!("../assets/icon.png")).fit_to_exact_size(Vec2::splat(64.0)));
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
                theme::label(ui, "Keep your accounts, logins and wishes in one locked file, for the people you trust.");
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
                theme::label(ui, "Password hint (shown on the unlock screen, not encrypted)");
                theme::field(ui, &mut f.hint, "e.g. Same as the wifi card in the kitchen drawer", w, false);
                ui.add_space(4.0);
                if let Some(v) = &f.imported {
                    egui::Frame::new().fill(ACCENT_DARK.gamma_multiply(0.5)).corner_radius(8).inner_margin(10).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(format!("Found {STARTER_FILE}. Its {} accounts will be added.", v.accounts.len())).color(ACCENT));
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
            let Screen::Create(f) = std::mem::replace(&mut self.screen, Screen::Main) else { return };
            match crypto::new_key(&f.pw1) {
                Ok(key) => {
                    let vault = match f.imported.clone() {
                        Some(mut v) => {
                            v.start.owner_name = f.owner.trim().into();
                            v.start.for_name = f.for_name.trim().into();
                            v.next_id = v.next_id.max(v.accounts.iter().map(|a| a.id).max().unwrap_or(0));
                            if v.start.first_steps.is_empty() {
                                v.start.first_steps = Vault::new_generic(&f.owner, "", false).start.first_steps;
                            }
                            v
                        }
                        None => Vault::new_generic(&f.owner, &f.for_name, f.starter),
                    };
                    self.open_main(key, vault, f.hint.clone());
                    self.save();
                }
                Err(e) => self.screen = Screen::Create(SetupForm { error: e, ..f }),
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
                    egui::Frame::new().fill(theme::FIELD).corner_radius(8).inner_margin(10).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(format!("Hint: {hint}")).color(MUTED));
                    });
                }
                ui.add_space(10.0);
                let w = ui.available_width();
                let resp = theme::field(ui, pw, "Master password", w, true);
                if !resp.has_focus() && pw.is_empty() && error.is_empty() {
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
                .and_then(|s| serde_json::from_str::<crypto::VaultFile>(&s).map_err(|_| "The vault file is damaged.".to_string()))
                .and_then(|f| {
                    let hint = f.hint.clone();
                    crypto::decrypt(&f, &pw).map(|(k, pt)| (k, pt, hint))
                })
                .and_then(|(k, pt, hint)| serde_json::from_slice::<Vault>(&pt).map(|v| (k, v, hint)).map_err(|_| "The vault file is damaged.".to_string()));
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
            .frame(egui::Frame::new().fill(SURFACE).inner_margin(egui::Margin::symmetric(16, 10)).stroke(egui::Stroke::new(1.0, BORDER)))
            .show(root, |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::Image::new(egui::include_image!("../assets/icon.png")).fit_to_exact_size(Vec2::splat(26.0)));
                    theme::wordmark(ui, 20.0);
                    ui.add_space(24.0);
                    for (tab, name) in [(Tab::Start, "Start here"), (Tab::Accounts, "Accounts")] {
                        let sel = self.tab == tab;
                        let btn = egui::Button::new(RichText::new(name).color(if sel { ACCENT } else { MUTED }))
                            .fill(if sel { ACCENT_DARK.gamma_multiply(0.6) } else { egui::Color32::TRANSPARENT })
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
            Tab::Start => self.start_tab(root),
            Tab::Accounts => self.accounts_tab(root),
        }
    }

    fn start_tab(&mut self, root: &mut egui::Ui) {
        let mut changed = false;
        egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::BG).inner_margin(24)).show(root, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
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
                    changed |= theme::multiline(ui, &mut self.vault.start.first_steps, 4, w).changed();
                });
                ui.add_space(12.0);
                theme::card(ui, |ui| {
                    ui.set_width(w);
                    ui.label(RichText::new("Details").size(17.0).strong());
                    ui.add_space(4.0);
                    theme::label(ui, "Someone who can help with the technical side");
                    changed |= theme::field(ui, &mut self.vault.start.helper, "Name and phone number", w, false).changed();
                    theme::label(ui, "Last updated");
                    changed |= theme::field(ui, &mut self.vault.start.last_updated, "e.g. December 2026", w, false).changed();
                    theme::label(ui, "Password hint on the unlock screen (not encrypted)");
                    changed |= theme::field(ui, &mut self.hint, "", w, false).changed();
                });
                ui.add_space(12.0);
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
        if changed {
            self.save();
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
                        match check_new_password(p1, p2).and_then(|_| crypto::new_key(p1)) {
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

    fn accounts_tab(&mut self, root: &mut egui::Ui) {
        let mut clicked = None;
        let mut add = false;
        egui::Panel::left("list")
            .resizable(false)
            .exact_size(290.0)
            .frame(egui::Frame::new().fill(SURFACE).inner_margin(14).stroke(egui::Stroke::new(1.0, BORDER)))
            .show(root, |ui| {
                let w = ui.available_width();
                if theme::primary_wide(ui, "＋  Add account", w, 34.0).clicked() {
                    add = true;
                }
                ui.add_space(4.0);
                theme::field(ui, &mut self.search, "🔍  Search accounts", w, false);
                ui.add_space(6.0);

                let q = self.search.to_lowercase();
                let mut accts: Vec<&Account> = self
                    .vault
                    .accounts
                    .iter()
                    .filter(|a| q.is_empty() || format!("{} {} {} {} {}", a.service, a.category, a.purpose, a.login, a.notes).to_lowercase().contains(&q))
                    .collect();
                accts.sort_by(|a, b| (a.category.to_lowercase(), a.service.to_lowercase()).cmp(&(b.category.to_lowercase(), b.service.to_lowercase())));
                if accts.is_empty() {
                    ui.add_space(10.0);
                    theme::label(ui, if q.is_empty() { "No accounts yet." } else { "No matches." });
                }
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.with_layout(Layout::top_down_justified(Align::Min), |ui| {
                        let mut last_cat: Option<&str> = None;
                        for a in &accts {
                            if last_cat != Some(a.category.as_str()) {
                                let cat = if a.category.is_empty() { "Uncategorized" } else { &a.category };
                                let n = accts.iter().filter(|x| x.category == a.category).count();
                                ui.add_space(8.0);
                                ui.label(RichText::new(format!("{}  ·  {n}", cat.to_uppercase())).size(11.5).color(MUTED).strong());
                                last_cat = Some(a.category.as_str());
                            }
                            let sel = self.selected == Some(a.id) && self.draft.is_none();
                            let text = RichText::new(&a.service).color(if sel { egui::Color32::WHITE } else { TEXT });
                            let btn = egui::Button::selectable(sel, text).min_size(Vec2::new(0.0, 30.0));
                            if ui.add(btn).clicked() {
                                clicked = Some(a.id);
                            }
                        }
                    });
                });
            });
        if add {
            self.draft = Some(Account::default());
            self.draft_is_new = true;
            self.selected = None;
            self.confirm_delete = false;
            self.show_password = false;
        }
        if let Some(id) = clicked {
            self.select(id);
        }

        egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::BG).inner_margin(24)).show(root, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                if self.draft.is_some() {
                    self.form_ui(ui);
                } else if let Some(id) = self.selected {
                    self.details_ui(ui, id);
                } else {
                    ui.add_space(80.0);
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new("🗝").size(40.0).color(MUTED));
                        ui.add_space(6.0);
                        theme::label(ui, "Pick an account on the left, or add a new one.");
                    });
                }
            });
        });
    }

    fn details_ui(&mut self, ui: &mut egui::Ui, id: u64) {
        let Some(a) = self.vault.get(id).cloned() else {
            self.selected = None;
            return;
        };
        let mut go_to = None;
        let mut edit = false;
        let mut delete = false;
        let w = (ui.available_width() - 44.0).min(760.0);
        theme::card(ui, |ui| {
            ui.set_width(w);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.heading(&a.service);
                    if !a.category.is_empty() {
                        theme::label(ui, &a.category);
                    }
                });
                if !a.action.is_empty() {
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        theme::pill(ui, &a.action, theme::action_color(&a.action));
                    });
                }
            });
            ui.add_space(10.0);
            ui.separator();
            ui.add_space(10.0);

            egui::Grid::new("details").num_columns(2).spacing([24.0, 14.0]).min_col_width(130.0).show(ui, |ui| {
                let value = |ui: &mut egui::Ui, v: &str| {
                    if v.is_empty() {
                        ui.label(RichText::new("—").color(BORDER));
                    } else {
                        ui.add(egui::Label::new(v).wrap());
                    }
                };
                theme::label(ui, "What it's for");
                value(ui, &a.purpose);
                ui.end_row();

                theme::label(ui, "Login");
                ui.horizontal(|ui| {
                    value(ui, &a.login);
                    if !a.login.is_empty() && ui.small_button("Copy").clicked() {
                        ui.ctx().copy_text(a.login.clone());
                        self.set_status("✔ Login copied");
                    }
                });
                ui.end_row();

                theme::label(ui, "Password");
                ui.horizontal(|ui| {
                    if a.password.is_empty() {
                        value(ui, "");
                    } else {
                        let shown = if self.show_password { a.password.clone() } else { "••••••••••".into() };
                        ui.label(RichText::new(shown).monospace().color(TEXT));
                        if ui.small_button(if self.show_password { "Hide" } else { "Show" }).clicked() {
                            self.show_password = !self.show_password;
                        }
                        if ui.small_button("Copy").clicked() {
                            ui.ctx().copy_text(a.password.clone());
                            self.set_status("✔ Password copied");
                        }
                    }
                });
                ui.end_row();

                theme::label(ui, "2FA / recovery");
                value(ui, &a.recovery);
                ui.end_row();
                theme::label(ui, "Cost");
                value(ui, &a.cost);
                ui.end_row();
                theme::label(ui, "What to do");
                if a.action.is_empty() {
                    value(ui, "");
                } else {
                    ui.label(RichText::new(&a.action).color(theme::action_color(&a.action)));
                }
                ui.end_row();
                theme::label(ui, "Notes");
                value(ui, &a.notes);
                ui.end_row();

                theme::label(ui, "Linked accounts");
                ui.horizontal_wrapped(|ui| {
                    let links: Vec<&Account> = a.linked.iter().filter_map(|l| self.vault.get(*l)).collect();
                    if links.is_empty() {
                        value(ui, "");
                    }
                    for l in links {
                        if ui.add(egui::Button::new(RichText::new(format!("↗ {}", l.service)).color(ACCENT).size(13.5)).corner_radius(20)).clicked() {
                            go_to = Some(l.id);
                        }
                    }
                });
                ui.end_row();

                let backlinks: Vec<&Account> = self.vault.accounts.iter().filter(|o| o.linked.contains(&a.id)).collect();
                if !backlinks.is_empty() {
                    theme::label(ui, "Linked from");
                    ui.horizontal_wrapped(|ui| {
                        for l in backlinks {
                            if ui.add(egui::Button::new(RichText::new(format!("↙ {}", l.service)).color(ACCENT).size(13.5)).corner_radius(20)).clicked() {
                                go_to = Some(l.id);
                            }
                        }
                    });
                    ui.end_row();
                }
            });

            ui.add_space(16.0);
            ui.horizontal(|ui| {
                if theme::primary(ui, "✏  Edit").clicked() {
                    edit = true;
                }
                if !self.confirm_delete {
                    if theme::danger(ui, "Delete").clicked() {
                        self.confirm_delete = true;
                    }
                } else {
                    ui.label(RichText::new("Delete this account?").color(DANGER));
                    if theme::danger(ui, "Yes, delete").clicked() {
                        delete = true;
                    }
                    if theme::secondary(ui, "No").clicked() {
                        self.confirm_delete = false;
                    }
                }
            });
        });

        if edit {
            self.draft = Some(a.clone());
            self.draft_is_new = false;
            self.show_password = false;
        }
        if delete {
            self.vault.accounts.retain(|x| x.id != a.id);
            for o in self.vault.accounts.iter_mut() {
                o.linked.retain(|l| *l != a.id);
            }
            self.selected = None;
            self.confirm_delete = false;
            self.save();
        }
        if let Some(id) = go_to {
            self.select(id);
        }
    }

    fn form_ui(&mut self, ui: &mut egui::Ui) {
        let categories = self.vault.categories();
        let others: Vec<(u64, String)> = self.vault.accounts.iter().map(|a| (a.id, a.service.clone())).collect();
        let is_new = self.draft_is_new;
        let mut save = false;
        let mut cancel = false;
        let mut error = String::new();
        let show_pw = &mut self.show_password;
        let Some(d) = &mut self.draft else { return };

        let card_w = (ui.available_width() - 44.0).min(760.0);
        theme::card(ui, |ui| {
            ui.set_width(card_w);
            ui.heading(if is_new { "New account" } else { "Edit account" });
            ui.add_space(12.0);
            let w = (card_w - 180.0).max(220.0);
            egui::Grid::new("form").num_columns(2).spacing([20.0, 12.0]).min_col_width(150.0).show(ui, |ui| {
                theme::label(ui, "Service");
                theme::field(ui, &mut d.service, "e.g. Netflix (required)", w, false);
                ui.end_row();

                theme::label(ui, "Category");
                ui.horizontal(|ui| {
                    theme::field(ui, &mut d.category, "e.g. Subscriptions", w - 96.0, false);
                    egui::ComboBox::from_id_salt("cat").selected_text("Pick").width(80.0).show_ui(ui, |ui| {
                        for c in &categories {
                            ui.selectable_value(&mut d.category, c.clone(), c);
                        }
                    });
                });
                ui.end_row();

                theme::label(ui, "What it's for");
                theme::field(ui, &mut d.purpose, "", w, false);
                ui.end_row();

                theme::label(ui, "Login email / username");
                theme::field(ui, &mut d.login, "", w, false);
                ui.end_row();

                theme::label(ui, "Password");
                ui.horizontal(|ui| {
                    theme::field(ui, &mut d.password, "", w - 70.0, !*show_pw);
                    if ui.button(if *show_pw { "Hide" } else { "Show" }).clicked() {
                        *show_pw = !*show_pw;
                    }
                });
                ui.end_row();

                theme::label(ui, "2FA / recovery");
                theme::field(ui, &mut d.recovery, "e.g. codes go to my phone", w, false);
                ui.end_row();

                theme::label(ui, "Cost");
                theme::field(ui, &mut d.cost, "e.g. $12.99/month", w, false);
                ui.end_row();

                theme::label(ui, "What to do");
                egui::ComboBox::from_id_salt("action")
                    .selected_text(if d.action.is_empty() { RichText::new("Choose…").color(MUTED) } else { RichText::new(d.action.as_str()).color(theme::action_color(&d.action)) })
                    .width(220.0)
                    .show_ui(ui, |ui| {
                        for a in ACTIONS {
                            let text = if a.is_empty() { RichText::new("(not decided)").color(MUTED) } else { RichText::new(a).color(theme::action_color(a)) };
                            ui.selectable_value(&mut d.action, a.to_string(), text);
                        }
                    });
                ui.end_row();

                theme::label(ui, "Notes");
                theme::multiline(ui, &mut d.notes, 3, w);
                ui.end_row();

                theme::label(ui, "Linked accounts");
                ui.vertical(|ui| {
                    ui.label(RichText::new("Accounts this one depends on or connects to").size(13.0).color(MUTED));
                    egui::Frame::new().fill(theme::FIELD).corner_radius(8).inner_margin(10).show(ui, |ui| {
                        ui.set_width(w - 20.0);
                        egui::ScrollArea::vertical().id_salt("links").max_height(190.0).min_scrolled_height(190.0).auto_shrink([false, true]).show(ui, |ui| {
                            for (id, name) in &others {
                                if *id == d.id {
                                    continue;
                                }
                                let mut on = d.linked.contains(id);
                                if ui.checkbox(&mut on, name).changed() {
                                    if on {
                                        d.linked.push(*id);
                                    } else {
                                        d.linked.retain(|x| x != id);
                                    }
                                }
                            }
                        });
                    });
                });
                ui.end_row();
            });

            ui.add_space(16.0);
            ui.horizontal(|ui| {
                if theme::primary(ui, "Save").clicked() {
                    if d.service.trim().is_empty() {
                        error = "Give the account a name first.".into();
                    } else {
                        save = true;
                    }
                }
                if theme::secondary(ui, "Cancel").clicked() {
                    cancel = true;
                }
                if !error.is_empty() {
                    ui.colored_label(DANGER, error.as_str());
                }
            });
        });

        if save {
            let mut d = self.draft.take().unwrap();
            if is_new {
                self.vault.next_id += 1;
                d.id = self.vault.next_id;
                self.vault.accounts.push(d.clone());
            } else if let Some(slot) = self.vault.accounts.iter_mut().find(|a| a.id == d.id) {
                *slot = d.clone();
            }
            self.selected = Some(d.id);
            self.show_password = false;
            self.save();
        } else if cancel {
            self.draft = None;
            self.show_password = false;
        }
    }
}

/// Set by the launcher on the app process: which renderer to use ("glow" or "wgpu").
const RENDERER_ENV: &str = "SKYNR_KEEP_RENDERER";
/// Set by the launcher on the app process: a file to create once the window is up.
const READY_ENV: &str = "SKYNR_KEEP_READY";
const LOG_FILE: &str = "skynr-keep.log";
/// How long to wait for the first frame before treating the graphics setup as stuck.
const STARTUP_TIMEOUT: Duration = Duration::from_secs(10);
/// Exit code the app process uses when its renderer failed or stalled before the window appeared.
const RENDERER_FAILED: i32 = 3;

/// Set once the first frame has been drawn.
static FIRST_FRAME: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// When the first frame was drawn.
static FIRST_FRAME_AT: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
/// Set once the launcher has been told the window is working.
static REPORTED_READY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// How long the window must run before a crash no longer counts as a start-up problem.
const READY_AFTER: Duration = Duration::from_secs(3);

/// Called on every frame. Tells the launcher once the window has been running steadily.
fn mark_frame(ctx: &egui::Context) {
    use std::sync::atomic::Ordering::SeqCst;
    FIRST_FRAME.store(true, SeqCst);
    let first = *FIRST_FRAME_AT.get_or_init(Instant::now);
    if REPORTED_READY.load(SeqCst) {
        return;
    }
    if first.elapsed() >= READY_AFTER {
        REPORTED_READY.store(true, SeqCst);
        if let Ok(path) = std::env::var(READY_ENV) {
            let _ = std::fs::write(path, b"ready");
        }
    } else {
        ctx.request_repaint_after(Duration::from_millis(250));
    }
}

fn run(renderer: eframe::Renderer) -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).ok();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Skynr Keep")
        .with_inner_size([1040.0, 720.0])
        .with_min_inner_size([820.0, 560.0]);
    if let Some(icon) = icon {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, renderer, ..Default::default() };
    eframe::run_native(
        "Skynr Keep",
        options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(App::new(cc)))
        }),
    )
}

/// Where the log goes: next to the program, or the temp folder if that isn't writable.
fn log_path() -> PathBuf {
    let beside = vault_path().with_file_name(LOG_FILE);
    if std::fs::OpenOptions::new().create(true).append(true).open(&beside).is_ok() {
        beside
    } else {
        std::env::temp_dir().join(LOG_FILE)
    }
}

/// Add a line to the log.
fn log(msg: &str) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(log_path()) {
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let _ = writeln!(f, "[{secs}] {msg}");
    }
}

/// Tell the user the app couldn't start. The app has no console window on Windows, so use a message box.
fn show_fatal(msg: &str) {
    let text = format!(
        "Skynr Keep couldn't start.\n\n{msg}\n\nDetails were saved to:\n{}",
        log_path().display()
    );
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
        let wide = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
        let (t, c) = (wide(&text), wide("Skynr Keep"));
        unsafe {
            MessageBoxW(std::ptr::null_mut(), t.as_ptr(), c.as_ptr(), MB_OK | MB_ICONERROR);
        }
    }
    #[cfg(not(windows))]
    eprintln!("{text}");
}

fn renderer_name(r: &str) -> &'static str {
    if r == "glow" { "OpenGL" } else { "wgpu" }
}

/// The app itself, running in a process started by the launcher.
fn run_app(renderer: &str) -> i32 {
    std::panic::set_hook(Box::new(|info| log(&format!("panic: {info}"))));
    log(&format!("app process: starting with the {} renderer", renderer_name(renderer)));

    // Some graphics drivers hang instead of failing, and the window stays hidden until
    // the first frame is drawn. If nothing has been drawn in time, let the launcher retry.
    std::thread::spawn(|| {
        std::thread::sleep(STARTUP_TIMEOUT);
        if !FIRST_FRAME.load(std::sync::atomic::Ordering::SeqCst) {
            log("app process: no window after 10 seconds");
            std::process::exit(RENDERER_FAILED);
        }
    });

    let r = if renderer == "glow" { eframe::Renderer::Glow } else { eframe::Renderer::Wgpu };
    let error = match std::panic::catch_unwind(|| run(r)) {
        Ok(Ok(())) => return 0,
        Ok(Err(e)) => e.to_string(),
        Err(p) => p
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_else(|| "unknown error".into()),
    };
    log(&format!("app process: {} renderer failed: {error}", renderer_name(renderer)));
    if REPORTED_READY.load(std::sync::atomic::Ordering::SeqCst) { 1 } else { RENDERER_FAILED }
}

fn describe_exit(status: std::process::ExitStatus) -> String {
    match status.code() {
        Some(c) => format!("exit code {c} (0x{:08X})", c as u32),
        None => "a signal".into(),
    }
}

/// The launcher: runs the app in a separate process, so a crash inside a graphics
/// driver can be caught and the app restarted with the other renderer.
fn launch() -> i32 {
    log(&format!("launcher: Skynr Keep {} starting", env!("CARGO_PKG_VERSION")));
    let Ok(exe) = std::env::current_exe() else {
        show_fatal("Couldn't find the program's own location.");
        return 1;
    };
    // OpenGL is the most widely compatible choice on Windows; elsewhere wgpu first.
    let order: [&str; 2] = if cfg!(windows) { ["glow", "wgpu"] } else { ["wgpu", "glow"] };
    let mut failures = Vec::new();
    for renderer in order {
        let ready = std::env::temp_dir().join(format!("skynr-keep-{}-{renderer}.ready", std::process::id()));
        let _ = std::fs::remove_file(&ready);
        let status = std::process::Command::new(&exe)
            .args(std::env::args_os().skip(1))
            .env(RENDERER_ENV, renderer)
            .env(READY_ENV, &ready)
            .status();
        let was_ready = ready.exists();
        let _ = std::fs::remove_file(&ready);
        match status {
            Ok(s) if s.success() => return 0,
            Ok(s) => {
                let what = describe_exit(s);
                log(&format!("launcher: {} app process ended with {what}", renderer_name(renderer)));
                if was_ready {
                    // The window was up, so this wasn't a start-up problem. Don't reopen it.
                    show_fatal(&format!("The program closed unexpectedly ({what})."));
                    return 1;
                }
                failures.push(format!("{}: {what}", renderer_name(renderer)));
            }
            Err(e) => {
                log(&format!("launcher: couldn't start the app process: {e}"));
                failures.push(format!("{}: couldn't start ({e})", renderer_name(renderer)));
            }
        }
    }
    show_fatal(&format!(
        "The graphics setup failed in both drawing modes.\n\n{}\n\nUpdating your graphics driver usually fixes this.",
        failures.join("\n")
    ));
    1
}

fn main() {
    let code = match std::env::var(RENDERER_ENV) {
        Ok(renderer) => run_app(&renderer),
        Err(_) => launch(),
    };
    std::process::exit(code);
}
