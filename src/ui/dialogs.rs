//! The dialogs and confirmations that are open.

use egui::Vec2;

use crate::app::{App, InputAction, Notice};
use crate::db::{ColumnDef, ForeignKeyDef};
use crate::i18n::{self, fill};

use super::confirm::{show_confirm, show_destructive_confirm};

impl App {
    pub(crate) fn show_dialogs(&mut self, ctx: &egui::Context) {
        // ── Single-field input dialog ─────────────────────────────────────────
        if let Some(ref mut dialog) = self.input_dialog {
            let mut open = true;
            let action = dialog.action.clone();
            let t = i18n::get(&self.settings.language);
            let (title, label) = match &action {
                InputAction::RenameTable(table) => {
                    (t.rename, fill(t.rename_table_prompt, &[("table", table)]))
                }
                InputAction::ImportCsvName(_) => {
                    (t.table_name_title, t.enter_table_name.to_string())
                }
            };

            egui::Window::new(title)
                .collapsible(false)
                .resizable(false)
                .open(&mut open)
                .show(ctx, |ui| {
                    ui.label(&label);
                    let resp =
                        ui.text_edit_singleline(&mut self.input_dialog.as_mut().unwrap().value);
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        let value = self.input_dialog.take().unwrap().value;
                        self.execute_input_action(action, value);
                        return;
                    }
                    ui.horizontal(|ui| {
                        if ui.button(self.t().cancel).clicked() {
                            self.input_dialog = None;
                        }
                        if ui.button(self.t().save).clicked() {
                            let value = self.input_dialog.take().unwrap().value;
                            self.execute_input_action(action, value);
                        }
                    });
                });
            if !open {
                self.input_dialog = None;
            }
        }

        // ── Create table dialog ───────────────────────────────────────────────
        {
            let tables = self.tables.clone();
            let t = self.t();
            let title = t.create_table_title;
            let mut open = true;
            let mut result: Option<(String, Vec<ColumnDef>, Vec<ForeignKeyDef>)> = None;

            if self.create_table_dialog.is_some() {
                egui::Window::new(title)
                    .collapsible(false)
                    .min_width(680.0)
                    .open(&mut open)
                    .show(ctx, |ui| {
                        if let Some(dlg) = self.create_table_dialog.as_mut() {
                            result = dlg.show(ui, t, &tables);
                        }
                    });

                if let Some((name, cols, fks)) = result {
                    if let Some(db) = &self.db {
                        match db.create_table(&name, &cols, &fks) {
                            Ok(()) => {
                                self.refresh_tables();
                                self.load_table(&name);
                                self.notify(Notice::Success);
                                self.create_table_dialog = None;
                            }
                            Err(e) => self.notify(Notice::Database(e)),
                        }
                    }
                }
                if !open {
                    self.create_table_dialog = None;
                }
            }
        }

        // ── Edit / Insert record dialog ───────────────────────────────────────
        {
            let t = self.t();
            let is_insert = self
                .edit_dialog
                .as_ref()
                .map(|d| d.rowid.is_none())
                .unwrap_or(false);
            let title = if is_insert {
                t.new_record
            } else {
                t.edit_values
            };
            let mut open = true;
            let mut action: Option<Result<Vec<(String, String)>, ()>> = None;

            if self.edit_dialog.is_some() {
                egui::Window::new(title)
                    .collapsible(false)
                    .min_width(440.0)
                    .open(&mut open)
                    .show(ctx, |ui| {
                        if let Some(dlg) = self.edit_dialog.as_mut() {
                            action = dlg.show(ui, t);
                        }
                    });

                match action {
                    Some(Ok(pairs)) => {
                        let table = self.selected_table.clone().unwrap_or_default();
                        let rowid = self.edit_dialog.as_ref().and_then(|d| d.rowid);
                        let result = if let Some(rid) = rowid {
                            self.db.as_ref().unwrap().update_record(&table, rid, &pairs)
                        } else {
                            self.db.as_ref().unwrap().insert_record(&table, &pairs)
                        };
                        match result {
                            Ok(()) => {
                                self.notify(if rowid.is_some() {
                                    Notice::RecordUpdated
                                } else {
                                    Notice::RecordInserted
                                });
                                self.edit_dialog = None;
                                self.start_data_load(self.current_page, rowid.is_none());
                            }
                            Err(e) => self.notify(Notice::Database(e)),
                        }
                    }
                    Some(Err(())) => self.edit_dialog = None,
                    None => {}
                }
                if !open {
                    self.edit_dialog = None;
                }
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

        // ── VACUUM confirmation ──────────────────────────────────────────────
        if self.confirm_vacuum {
            let t = self.t();
            let answer = show_confirm(
                ctx,
                t.compact_db,
                t.vacuum_confirm,
                None,
                t.compact,
                t.cancel,
            );
            if answer.is_some() {
                self.confirm_vacuum = false;
            }
            if answer == Some(true) {
                self.do_vacuum();
            }
        }

        // ── Drop table confirmation ───────────────────────────────────────────
        if let Some(table) = self.confirm_drop_table.clone() {
            let t = self.t();
            let message = fill(t.confirm_delete_table, &[("table", &table)]);
            let answer = show_destructive_confirm(
                ctx,
                t.warning,
                &message,
                t.drop_table_warning,
                t.delete,
                t.cancel,
            );
            if answer.is_some() {
                self.confirm_drop_table = None;
            }
            if answer == Some(true) {
                self.execute_drop_table(&table);
            }
        }

        // ── Delete record confirmation ────────────────────────────────────────
        if let Some((table, rowid)) = self.confirm_delete_record.clone() {
            let t = self.t();
            let message = fill(t.confirm_delete_record, &[("rowid", &rowid.to_string())]);
            let answer = show_destructive_confirm(
                ctx,
                t.warning,
                &message,
                t.delete_record_warning,
                t.delete,
                t.cancel,
            );
            if answer.is_some() {
                self.confirm_delete_record = None;
            }
            if answer == Some(true) {
                self.execute_delete_record(&table, rowid);
            }
        }
    }
}
