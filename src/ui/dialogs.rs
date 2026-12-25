//! The dialogs and confirmations that are open.

use egui::Vec2;

use super::Gui;
use crate::app::{NameAction, PendingAction};
use crate::i18n::{self, fill};

use super::confirm::{show_confirm, show_destructive_confirm};
use super::{create_table, edit_record};

impl Gui {
    pub(crate) fn show_dialogs(&mut self, ctx: &egui::Context) {
        // ── Single-field name dialog ──────────────────────────────────────────
        if let Some(form) = &self.app.name_form {
            let t = i18n::get(&self.app.settings.language);
            let (title, label) = match &form.action {
                NameAction::RenameTable(table) => {
                    (t.rename, fill(t.rename_table_prompt, &[("table", table)]))
                }
                NameAction::ImportCsv(_) => (t.table_name_title, t.enter_table_name.to_string()),
            };
            let mut open = true;

            egui::Window::new(title)
                .collapsible(false)
                .resizable(false)
                .open(&mut open)
                .show(ctx, |ui| {
                    ui.label(&label);
                    let Some(form) = self.app.name_form.as_mut() else {
                        return;
                    };
                    let resp = ui.text_edit_singleline(&mut form.value);
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        self.app.submit_name_form();
                        return;
                    }
                    ui.horizontal(|ui| {
                        if ui.button(t.cancel).clicked() {
                            self.app.name_form = None;
                        }
                        if ui.button(t.save).clicked() {
                            self.app.submit_name_form();
                        }
                    });
                });
            if !open {
                self.app.name_form = None;
            }
        }

        // ── Create table dialog ───────────────────────────────────────────────
        {
            let tables = self.app.tables.clone();
            let t = self.t();
            let mut open = true;
            let mut save = false;

            if let Some(form) = self.app.table_form.as_mut() {
                egui::Window::new(t.create_table_title)
                    .collapsible(false)
                    .min_width(680.0)
                    .open(&mut open)
                    .show(ctx, |ui| {
                        save = create_table::show(form, ui, t, &tables);
                    });
            }
            if save {
                self.app.submit_table_form();
            }
            if !open {
                self.app.table_form = None;
            }
        }

        // ── Edit / Insert record dialog ───────────────────────────────────────
        {
            let t = self.t();
            let mut open = true;
            let mut answer = None;

            if let Some(form) = self.app.record_form.as_mut() {
                let action = if form.rowid.is_none() {
                    t.new_record
                } else {
                    t.edit_values
                };
                // The table is named because another one can be selected meanwhile.
                egui::Window::new(format!("{action}: {}", form.table))
                    .id(egui::Id::unique("record_form"))
                    .collapsible(false)
                    .min_width(440.0)
                    .open(&mut open)
                    .show(ctx, |ui| {
                        answer = edit_record::show(form, ui, t);
                    });
            }
            match answer {
                Some(true) => self.app.submit_record_form(),
                Some(false) => self.app.record_form = None,
                None => {}
            }
            if !open {
                self.app.record_form = None;
            }
        }

        // ── ERD window ────────────────────────────────────────────────────────
        {
            let t = self.t();
            let mut open = true;
            if self.erd_window.is_some() {
                egui::Window::new(t.erd_view)
                    .min_size(Vec2::new(800.0, 600.0))
                    .open(&mut open)
                    .show(ctx, |ui| {
                        if let Some(erd) = self.erd_window.as_mut() {
                            erd.show(ui);
                        }
                    });
                if !open {
                    self.erd_window = None;
                }
            }
        }

        self.show_confirmation(ctx);
    }

    /// The confirmation of the pending action, if there is one.
    fn show_confirmation(&mut self, ctx: &egui::Context) {
        let Some(action) = self.app.pending_action().cloned() else {
            return;
        };
        let t = self.t();
        let answer = match action {
            PendingAction::Compact => show_confirm(
                ctx,
                t.compact_db,
                t.vacuum_confirm,
                None,
                t.compact,
                t.cancel,
            ),
            PendingAction::DropTable(table) => show_destructive_confirm(
                ctx,
                t.warning,
                &fill(t.confirm_delete_table, &[("table", &table)]),
                t.drop_table_warning,
                t.delete,
                t.cancel,
            ),
            PendingAction::DeleteRecord { rowid, .. } => show_destructive_confirm(
                ctx,
                t.warning,
                &fill(t.confirm_delete_record, &[("rowid", &rowid.to_string())]),
                t.delete_record_warning,
                t.delete,
                t.cancel,
            ),
        };
        match answer {
            Some(true) => self.app.confirm(),
            Some(false) => self.app.cancel(),
            None => {}
        }
    }
}
