use egui::{Color32, RichText, ScrollArea, Ui};

use super::Gui;
use crate::app::PendingAction;
use crate::i18n::fill;

impl Gui {
    pub(crate) fn show_sidebar(&mut self, ui: &mut Ui, _ctx: &egui::Context) {
        ui.add_space(8.0);
        ui.heading(self.t().db_explorer);
        ui.separator();

        if ui.button(self.t().load_db).clicked() {
            self.choose_database();
        }

        let db_loaded = self.app.db.is_some();

        ui.add_enabled_ui(db_loaded, |ui| {
            if ui.button(self.t().import_csv).clicked() {
                self.choose_csv();
            }
            if ui.button(self.t().new_table).clicked() {
                self.app.open_table_form();
            }
            if ui.button(self.t().compact_db).clicked() {
                self.app.ask(PendingAction::Compact);
            }
            if ui.button(self.t().check_integrity).clicked() {
                self.app.start_integrity_check();
            }
            if ui.button(self.t().erd_view).clicked() {
                self.show_erd();
            }
        });

        ui.separator();

        if !self.app.db_path.is_empty() {
            let filename = std::path::Path::new(&self.app.db_path)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            ui.label(
                RichText::new(fill(self.t().file_loaded, &[("file", &filename)]))
                    .small()
                    .color(Color32::GRAY),
            );
        }

        ui.add_space(4.0);
        ui.label(self.t().tables);
        let hint = self.t().search_placeholder;
        ui.add_enabled(
            db_loaded,
            egui::TextEdit::singleline(&mut self.app.table_search)
                .hint_text(hint)
                .desired_width(f32::INFINITY),
        );

        ui.separator();

        let search_lower = self.app.table_search.to_lowercase();
        ScrollArea::vertical().id_salt("table_list").show(ui, |ui| {
            let tables: Vec<String> = self
                .app
                .tables
                .iter()
                .filter(|t| search_lower.is_empty() || t.to_lowercase().contains(&search_lower))
                .cloned()
                .collect();

            let mut to_load: Option<String> = None;
            let mut ctx_table: Option<(String, egui::Pos2)> = None;

            for table in &tables {
                let selected = self.app.selected_table.as_deref() == Some(table.as_str());
                let resp = ui.selectable_label(selected, table);
                if resp.clicked() {
                    to_load = Some(table.clone());
                }
                if resp.secondary_clicked() {
                    let pos = resp.interact_pointer_pos().unwrap_or(resp.rect.center());
                    ctx_table = Some((table.clone(), pos));
                }
            }

            if let Some(t) = to_load {
                self.app.load_table(&t);
            }
            if let Some(t) = ctx_table {
                self.sidebar_ctx_table = Some(t);
                self.tree_ctx_row = None;
                self.ctx_menu_just_opened = true;
            }
        });
    }
}
