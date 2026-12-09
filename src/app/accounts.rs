//! The Accounts tab: the list, an account's details, and the add/edit form.

use super::{ACTIONS, App};
use crate::theme::{self, ACCENT, BORDER, DANGER, MUTED, SURFACE, TEXT};
use crate::vault::Account;
use eframe::egui::{self, Align, Layout, RichText, Vec2};

impl App {
    pub(super) fn accounts_tab(&mut self, root: &mut egui::Ui) {
        let mut clicked = None;
        let mut add = false;
        egui::Panel::left("list")
            .resizable(false)
            .exact_size(290.0)
            .frame(
                egui::Frame::new()
                    .fill(SURFACE)
                    .inner_margin(14)
                    .stroke(egui::Stroke::new(1.0, BORDER)),
            )
            .show(root, |ui| {
                let w = ui.available_width();
                if theme::primary_wide(ui, "＋  Add account", w, 34.0).clicked() {
                    add = true;
                }
                ui.add_space(4.0);
                theme::field(ui, &mut self.search, "🔍  Search accounts", w, false);
                ui.add_space(6.0);
                clicked = self.account_list(ui);
            });
        if add {
            self.start_draft(Account::default(), true);
            self.selected = None;
        }
        if let Some(id) = clicked {
            self.select(id);
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(theme::BG).inner_margin(24))
            .show(root, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("account_view")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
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

    /// The searchable, grouped list of accounts. Returns the account that was clicked.
    fn account_list(&self, ui: &mut egui::Ui) -> Option<u64> {
        let mut clicked = None;
        let q = self.search.to_lowercase();
        let mut accts: Vec<&Account> = self
            .vault
            .accounts
            .iter()
            .filter(|a| {
                q.is_empty()
                    || format!(
                        "{} {} {} {} {}",
                        a.service, a.category, a.purpose, a.login, a.notes
                    )
                    .to_lowercase()
                    .contains(&q)
            })
            .collect();
        accts.sort_by_cached_key(|a| (a.category.to_lowercase(), a.service.to_lowercase()));
        if accts.is_empty() {
            ui.add_space(10.0);
            theme::label(
                ui,
                if q.is_empty() {
                    "No accounts yet."
                } else {
                    "No matches."
                },
            );
        }
        egui::ScrollArea::vertical()
            .id_salt("account_list")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.with_layout(Layout::top_down_justified(Align::Min), |ui| {
                    // Group by category, ignoring case ("Email" and "email" are one group),
                    // matching the sort order above.
                    let mut last_cat: Option<String> = None;
                    for a in &accts {
                        let key = a.category.to_lowercase();
                        if last_cat.as_deref() != Some(key.as_str()) {
                            let cat = if a.category.is_empty() {
                                "Uncategorized"
                            } else {
                                &a.category
                            };
                            let n = accts
                                .iter()
                                .filter(|x| x.category.to_lowercase() == key)
                                .count();
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(format!("{}  ·  {n}", cat.to_uppercase()))
                                    .size(11.5)
                                    .color(MUTED)
                                    .strong(),
                            );
                            last_cat = Some(key);
                        }
                        let sel = self.selected == Some(a.id) && self.draft.is_none();
                        let text = RichText::new(&a.service).color(if sel {
                            egui::Color32::WHITE
                        } else {
                            TEXT
                        });
                        let btn =
                            egui::Button::selectable(sel, text).min_size(Vec2::new(0.0, 30.0));
                        if ui.add(btn).clicked() {
                            clicked = Some(a.id);
                        }
                    }
                });
            });
        clicked
    }

    /// Open the form on `draft` (a blank account, or a copy of one being edited).
    fn start_draft(&mut self, draft: Account, is_new: bool) {
        self.draft = Some(draft);
        self.draft_is_new = is_new;
        self.form_error.clear();
        self.confirm_delete = false;
        self.show_password = false;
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

            go_to = self.detail_rows(ui, &a);

            ui.add_space(16.0);
            ui.horizontal(|ui| {
                if theme::primary(ui, "✏  Edit").clicked() {
                    edit = true;
                }
                if self.confirm_delete {
                    ui.label(RichText::new("Delete this account?").color(DANGER));
                    if theme::danger(ui, "Yes, delete").clicked() {
                        delete = true;
                    }
                    if theme::secondary(ui, "No").clicked() {
                        self.confirm_delete = false;
                    }
                } else if theme::danger(ui, "Delete").clicked() {
                    self.confirm_delete = true;
                }
            });
        });

        if edit {
            self.start_draft(a.clone(), false);
        }
        if delete {
            self.vault.accounts.retain(|x| x.id != a.id);
            for o in &mut self.vault.accounts {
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

    /// The labelled fields of one account. Returns a linked account that was clicked.
    fn detail_rows(&mut self, ui: &mut egui::Ui, a: &Account) -> Option<u64> {
        let mut go_to = None;
        egui::Grid::new("details")
            .num_columns(2)
            .spacing([24.0, 14.0])
            .min_col_width(130.0)
            .show(ui, |ui| {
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
                        let shown = if self.show_password {
                            a.password.clone()
                        } else {
                            "••••••••••".into()
                        };
                        ui.label(RichText::new(shown).monospace().color(TEXT));
                        if ui
                            .small_button(if self.show_password { "Hide" } else { "Show" })
                            .clicked()
                        {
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
                let links: Vec<&Account> =
                    a.linked.iter().filter_map(|l| self.vault.get(*l)).collect();
                go_to = go_to.or(link_buttons(ui, &links, "↗"));
                ui.end_row();

                let backlinks: Vec<&Account> = self
                    .vault
                    .accounts
                    .iter()
                    .filter(|o| o.linked.contains(&a.id))
                    .collect();
                if !backlinks.is_empty() {
                    theme::label(ui, "Linked from");
                    go_to = go_to.or(link_buttons(ui, &backlinks, "↙"));
                    ui.end_row();
                }
            });
        go_to
    }

    fn form_ui(&mut self, ui: &mut egui::Ui) {
        let categories = self.vault.categories();
        let others: Vec<(u64, String)> = self
            .vault
            .accounts
            .iter()
            .map(|a| (a.id, a.service.clone()))
            .collect();
        let is_new = self.draft_is_new;
        let mut save = false;
        let mut cancel = false;
        let show_pw = &mut self.show_password;
        let error = &mut self.form_error;
        let Some(d) = &mut self.draft else { return };

        let card_w = (ui.available_width() - 44.0).min(760.0);
        theme::card(ui, |ui| {
            ui.set_width(card_w);
            ui.heading(if is_new {
                "New account"
            } else {
                "Edit account"
            });
            ui.add_space(12.0);
            let w = (card_w - 180.0).max(220.0);
            egui::Grid::new("form")
                .num_columns(2)
                .spacing([20.0, 12.0])
                .min_col_width(150.0)
                .show(ui, |ui| {
                    theme::label(ui, "Service");
                    theme::field(ui, &mut d.service, "e.g. Netflix (required)", w, false);
                    ui.end_row();

                    theme::label(ui, "Category");
                    ui.horizontal(|ui| {
                        theme::field(ui, &mut d.category, "e.g. Subscriptions", w - 96.0, false);
                        egui::ComboBox::from_id_salt("cat")
                            .selected_text("Pick")
                            .width(80.0)
                            .show_ui(ui, |ui| {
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
                    action_picker(ui, &mut d.action);
                    ui.end_row();

                    theme::label(ui, "Notes");
                    theme::multiline(ui, &mut d.notes, 3, w);
                    ui.end_row();

                    theme::label(ui, "Linked accounts");
                    linked_picker(ui, d, &others, w);
                    ui.end_row();
                });

            ui.add_space(16.0);
            ui.horizontal(|ui| {
                if theme::primary(ui, "Save").clicked() {
                    if d.service.trim().is_empty() {
                        *error = "Give the account a name first.".into();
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
            self.commit_draft();
        } else if cancel {
            self.draft = None;
            self.form_error.clear();
            self.show_password = false;
        }
    }

    /// Store the form's account in the vault and save.
    fn commit_draft(&mut self) {
        let Some(mut d) = self.draft.take() else {
            return;
        };
        d.service = d.service.trim().into();
        d.category = d.category.trim().into();
        self.form_error.clear();
        if self.draft_is_new {
            self.vault.next_id += 1;
            d.id = self.vault.next_id;
            self.selected = Some(d.id);
            self.vault.accounts.push(d);
        } else {
            self.selected = Some(d.id);
            if let Some(slot) = self.vault.accounts.iter_mut().find(|a| a.id == d.id) {
                *slot = d;
            }
        }
        self.show_password = false;
        self.save();
    }
}

/// A field value, or a faint dash when it's empty.
fn value(ui: &mut egui::Ui, v: &str) {
    if v.is_empty() {
        ui.label(RichText::new("—").color(BORDER));
    } else {
        ui.add(egui::Label::new(v).wrap());
    }
}

/// A row of buttons that jump to other accounts. Returns the one clicked.
fn link_buttons(ui: &mut egui::Ui, accounts: &[&Account], arrow: &str) -> Option<u64> {
    let mut clicked = None;
    ui.horizontal_wrapped(|ui| {
        if accounts.is_empty() {
            value(ui, "");
        }
        for l in accounts {
            let text = RichText::new(format!("{arrow} {}", l.service))
                .color(ACCENT)
                .size(13.5);
            if ui.add(egui::Button::new(text).corner_radius(20)).clicked() {
                clicked = Some(l.id);
            }
        }
    });
    clicked
}

/// Drop-down for what should happen to the account.
fn action_picker(ui: &mut egui::Ui, action: &mut String) {
    let selected = if action.is_empty() {
        RichText::new("Choose…").color(MUTED)
    } else {
        RichText::new(action.as_str()).color(theme::action_color(action))
    };
    egui::ComboBox::from_id_salt("action")
        .selected_text(selected)
        .width(220.0)
        .show_ui(ui, |ui| {
            for a in ACTIONS {
                let text = if a.is_empty() {
                    RichText::new("(not decided)").color(MUTED)
                } else {
                    RichText::new(a).color(theme::action_color(a))
                };
                ui.selectable_value(action, a.to_string(), text);
            }
        });
}

/// Check list of the other accounts, to link this one to.
fn linked_picker(ui: &mut egui::Ui, d: &mut Account, others: &[(u64, String)], w: f32) {
    ui.vertical(|ui| {
        ui.label(
            RichText::new("Accounts this one depends on or connects to")
                .size(13.0)
                .color(MUTED),
        );
        egui::Frame::new()
            .fill(theme::FIELD)
            .corner_radius(8)
            .inner_margin(10)
            .show(ui, |ui| {
                ui.set_width(w - 20.0);
                egui::ScrollArea::vertical()
                    .id_salt("links")
                    .max_height(190.0)
                    .min_scrolled_height(190.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        for (id, name) in others {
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
}
