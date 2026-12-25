use egui::{Color32, RichText};

use super::Gui;
use crate::i18n::Language;

use crate::app::{AppTheme, PendingAction};

use super::style::SIDEBAR_WIDTH;

impl eframe::App for Gui {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.app.poll_async();

        if let Some((_, ref mut t)) = self.toast {
            *t -= ctx.input(|i| i.stable_dt) as f64;
            if *t <= 0.0 {
                self.toast = None;
            }
        }
        self.show_notices();
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = &ui.ctx().clone();
        ctx.request_repaint();

        egui::Panel::top("menu_bar").show(ui, |ui| {
            let menu_config = egui::containers::menu::MenuConfig::new()
                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
            egui::MenuBar::new().config(menu_config).ui(ui, |ui| {
                ui.menu_button(self.t().menu_file, |ui| {
                    if ui.button(self.t().new_db).clicked() {
                        self.choose_new_database();
                        ui.close();
                    }
                    if ui.button(self.t().load_db).clicked() {
                        self.choose_database();
                        ui.close();
                    }
                    if ui
                        .add_enabled(
                            self.app.db.is_some(),
                            egui::Button::new(self.t().import_csv),
                        )
                        .clicked()
                    {
                        self.choose_csv();
                        ui.close();
                    }
                    if ui
                        .add_enabled(
                            self.app.db.is_some(),
                            egui::Button::new(self.t().compact_db),
                        )
                        .clicked()
                    {
                        self.app.ask(PendingAction::Compact);
                        ui.close();
                    }
                    if ui
                        .add_enabled(
                            self.app.db.is_some(),
                            egui::Button::new(self.t().check_integrity),
                        )
                        .clicked()
                    {
                        self.app.start_integrity_check();
                        ui.close();
                    }
                });
                ui.menu_button(self.t().menu_table, |ui| {
                    if ui
                        .add_enabled(self.app.db.is_some(), egui::Button::new(self.t().new_table))
                        .clicked()
                    {
                        self.app.open_table_form();
                        ui.close();
                    }
                    if ui
                        .add_enabled(self.app.db.is_some(), egui::Button::new(self.t().erd_view))
                        .clicked()
                    {
                        self.show_erd();
                        ui.close();
                    }
                });
                ui.menu_button(self.t().menu_settings, |ui| {
                    let t = self.t();
                    ui.label(t.language_label);
                    if ui
                        .selectable_label(self.app.settings.language == Language::Pt, "Português")
                        .clicked()
                    {
                        self.app.settings.language = Language::Pt;
                        self.app.save_settings();
                    }
                    if ui
                        .selectable_label(self.app.settings.language == Language::En, "English")
                        .clicked()
                    {
                        self.app.settings.language = Language::En;
                        self.app.save_settings();
                    }
                    ui.separator();
                    ui.label(t.theme);
                    if ui
                        .selectable_label(self.app.settings.theme == AppTheme::Dark, t.theme_dark)
                        .clicked()
                    {
                        self.app.settings.theme = AppTheme::Dark;
                        ctx.set_visuals(egui::Visuals::dark());
                        self.app.save_settings();
                    }
                    if ui
                        .selectable_label(self.app.settings.theme == AppTheme::Light, t.theme_light)
                        .clicked()
                    {
                        self.app.settings.theme = AppTheme::Light;
                        ctx.set_visuals(egui::Visuals::light());
                        self.app.save_settings();
                    }
                    ui.separator();
                    ui.label(t.rows_per_page);
                    for &n in &[100usize, 500, 1000, 5000] {
                        if ui
                            .selectable_label(self.app.settings.rows_per_page == n, n.to_string())
                            .clicked()
                        {
                            self.app.settings.rows_per_page = n;
                            self.app.save_settings();
                            if self.app.selected_table.is_some() {
                                let table = self.app.selected_table.clone().unwrap();
                                self.app.load_table(&table.clone());
                            }
                        }
                    }
                });
                if ui.button(self.t().menu_about).clicked() {
                    self.show_about = true;
                }
            });
        });

        egui::Panel::bottom("footer").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(self.t().footer_author)
                        .color(Color32::GRAY)
                        .small(),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some((ref msg, _)) = self.toast {
                        ui.label(RichText::new(msg).color(Color32::GOLD));
                    }
                });
            });
        });

        egui::Panel::left("sidebar")
            .exact_size(SIDEBAR_WIDTH)
            .resizable(false)
            .show(ui, |ui| {
                self.show_sidebar(ui, ctx);
            });

        egui::CentralPanel::default().show(ui, |ui| {
            self.show_main(ui, ctx);
        });

        self.show_dialogs(ctx);
        self.show_context_menus(ctx);
        self.show_about_window(ctx);
        self.show_integrity_window(ctx);
    }
}
