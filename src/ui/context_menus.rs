//! The menus opened with the right button or from a row.

use egui::{Color32, RichText};

use super::Gui;
use crate::app::PendingAction;

use super::confirm::show_context_area;

impl Gui {
    pub(crate) fn show_context_menus(&mut self, ctx: &egui::Context) {
        // The click that opens a menu must not also dismiss it.
        let just_opened = std::mem::take(&mut self.ctx_menu_just_opened);

        // ── Sidebar context menu (right-click on table) ───────────────────────
        if let Some((ref table, pos)) = self.sidebar_ctx_table.clone() {
            let dismissed = show_context_area(ctx, "sidebar_ctx", pos, just_opened, |ui| {
                if ui.button(self.t().rename).clicked() {
                    self.app.open_rename_form(table);
                    self.sidebar_ctx_table = None;
                }
                if ui
                    .button(RichText::new(self.t().delete).color(Color32::RED))
                    .clicked()
                {
                    self.app.ask(PendingAction::DropTable(table.clone()));
                    self.sidebar_ctx_table = None;
                }
            });

            if dismissed {
                self.sidebar_ctx_table = None;
            }
        }

        // ── Data row context menu (edit / delete row) ─────────────────────────
        if let Some((rowid, ref vals, pos)) = self.tree_ctx_row.clone() {
            let dismissed = show_context_area(ctx, "tree_ctx", pos, just_opened, |ui| {
                if ui.button(self.t().edit).clicked() {
                    self.app.open_edit_form(rowid, vals.clone());
                    self.tree_ctx_row = None;
                }
                if ui
                    .button(RichText::new(self.t().delete).color(Color32::RED))
                    .clicked()
                {
                    if let Some(table) = self.app.selected_table.clone() {
                        self.app.ask(PendingAction::DeleteRecord { table, rowid });
                    }
                    self.tree_ctx_row = None;
                }
            });

            if dismissed {
                self.tree_ctx_row = None;
            }
        }
    }
}
