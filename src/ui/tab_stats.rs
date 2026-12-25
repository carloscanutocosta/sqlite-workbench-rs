use egui::{Color32, RichText, ScrollArea, Ui};

use super::error_text::db_error;
use super::Gui;
use crate::i18n::fill;

impl Gui {
    pub(crate) fn show_stats_tab(&mut self, ui: &mut Ui) {
        if self.app.stats.loading {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(self.t().calculating_stats);
            });
            if ui.button(self.t().cancel).clicked() {
                self.app.stats.cancelled = true;
            }
            return;
        }

        if let Some(ref err) = self.app.stats.error.clone() {
            ui.colored_label(
                Color32::RED,
                fill(
                    self.t().stats_error,
                    &[("detail", &db_error(self.t(), err))],
                ),
            );
            return;
        }

        let table = self.app.selected_table.clone().unwrap_or_default();
        ui.horizontal(|ui| {
            if ui.button(self.t().export_stats).clicked() {
                self.choose_stats_file(&table);
            }
        });
        ui.separator();

        if let Some(ref data) = self.app.stats.result.clone() {
            let total = self.app.stats.total_rows;
            ScrollArea::vertical().show(ui, |ui| {
                ui.label(RichText::new(self.t().stats_title(&table, total)).strong());
                ui.separator();
                for (col, s) in data {
                    ui.collapsing(format!("[{col}]"), |ui| {
                        ui.label(fill(
                            self.t().stats_filled,
                            &[("count", &s.non_null_count.to_string())],
                        ));
                        ui.label(fill(
                            self.t().stats_empty,
                            &[("count", &s.null_count.to_string())],
                        ));
                        ui.label(fill(
                            self.t().stats_unique,
                            &[("count", &s.unique_count.to_string())],
                        ));
                        if let Some(ref v) = s.min_value {
                            ui.label(fill(self.t().stats_min, &[("value", v)]));
                        }
                        if let Some(ref v) = s.max_value {
                            ui.label(fill(self.t().stats_max, &[("value", v)]));
                        }
                        if let Some(a) = s.avg_value {
                            ui.label(fill(
                                self.t().stats_avg,
                                &[("value", &self.t().decimal(a, 4))],
                            ));
                        }
                        if !s.top_values.is_empty() {
                            ui.label(self.t().stats_top_values);
                            for (val, count) in s.top_values.iter().take(5) {
                                let pct = if total > 0 {
                                    *count as f64 / total as f64 * 100.0
                                } else {
                                    0.0
                                };
                                ui.label(format!(
                                    "  {val:<15}  {count}  ({}%)",
                                    self.t().decimal(pct, 1)
                                ));
                            }
                        }
                    });
                }
            });
        } else {
            ui.label(self.t().stats_no_data);
        }
    }
}
