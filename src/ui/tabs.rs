use egui::{Color32, RichText, ScrollArea, Ui};

use super::Gui;
use crate::app::ActiveTab;
use crate::i18n::fill;

impl Gui {
    pub(crate) fn show_main(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        if self.app.db.is_none() {
            ui.centered_and_justified(|ui| {
                ui.label(
                    RichText::new(self.t().no_file)
                        .heading()
                        .color(Color32::GRAY),
                );
            });
            return;
        }

        ui.horizontal(|ui| {
            let table_name = self.app.selected_table.clone().unwrap_or_default();
            if table_name.is_empty() {
                ui.label(RichText::new(self.t().no_file).color(Color32::GRAY));
            } else {
                ui.label(
                    RichText::new(fill(self.t().table_label, &[("table", &table_name)])).strong(),
                );
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add_enabled(
                        self.app.selected_table.is_some(),
                        egui::Button::new(self.t().new_record),
                    )
                    .clicked()
                {
                    self.app.open_insert_form();
                }
                if ui
                    .add_enabled(
                        self.app.selected_table.is_some(),
                        egui::Button::new(self.t().export),
                    )
                    .clicked()
                {
                    self.choose_export_file();
                }
            });
        });

        ui.separator();

        ui.horizontal(|ui| {
            let t = self.t();
            if ui
                .selectable_label(self.app.active_tab == ActiveTab::Data, t.tab_data)
                .clicked()
            {
                self.app.active_tab = ActiveTab::Data;
            }
            if ui
                .selectable_label(self.app.active_tab == ActiveTab::Schema, t.tab_schema)
                .clicked()
            {
                self.app.active_tab = ActiveTab::Schema;
            }
            if ui
                .selectable_label(self.app.active_tab == ActiveTab::Stats, t.tab_stats)
                .clicked()
            {
                self.app.active_tab = ActiveTab::Stats;
            }
            if ui
                .selectable_label(self.app.active_tab == ActiveTab::Sql, t.tab_sql)
                .clicked()
            {
                self.app.active_tab = ActiveTab::Sql;
            }
        });
        ui.separator();

        match self.app.active_tab.clone() {
            ActiveTab::Data => self.show_data_tab(ui),
            ActiveTab::Schema => self.show_schema_tab(ui),
            ActiveTab::Stats => self.show_stats_tab(ui),
            ActiveTab::Sql => self.show_sql_tab(ui, ctx),
        }
    }

    pub(crate) fn show_schema_tab(&mut self, ui: &mut Ui) {
        let mut schema = match &self.app.schema_text {
            Some(sql) => sql.clone(),
            None if self.app.selected_table.is_some() => self.t().schema_unavailable.to_string(),
            None => String::new(),
        };
        ScrollArea::both().show(ui, |ui| {
            ui.add(
                egui::TextEdit::multiline(&mut schema)
                    .font(egui::TextStyle::Monospace)
                    .desired_width(f32::INFINITY)
                    .interactive(false),
            );
        });
    }
}
