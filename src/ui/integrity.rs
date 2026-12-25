//! The window with the result of the integrity check.

use egui::ScrollArea;

use super::Gui;
use crate::db::IntegrityProblem;
use crate::i18n::{fill, T};

use super::error_text::db_error;

fn problem_text(t: &T, problem: &IntegrityProblem) -> String {
    match problem {
        IntegrityProblem::Engine(message) => message.clone(),
        IntegrityProblem::ForeignKey {
            table,
            rowid: Some(rowid),
            parent,
        } => fill(
            t.integrity_foreign_key,
            &[
                ("table", table),
                ("rowid", &rowid.to_string()),
                ("parent", parent),
            ],
        ),
        IntegrityProblem::ForeignKey {
            table,
            rowid: None,
            parent,
        } => fill(
            t.integrity_foreign_key_no_rowid,
            &[("table", table), ("parent", parent)],
        ),
    }
}

impl Gui {
    pub(crate) fn show_integrity_window(&mut self, ctx: &egui::Context) {
        let Some(result) = self.app.integrity.clone() else {
            return;
        };
        let t = self.t();
        let mut open = true;
        let mut close_clicked = false;

        egui::Window::new(t.check_integrity)
            .collapsible(false)
            .default_width(500.0)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .open(&mut open)
            .show(ctx, |ui| {
                match &*result.lock().unwrap() {
                    None => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(t.integrity_running);
                        });
                    }
                    Some(Err(e)) => {
                        ui.label(db_error(t, e));
                    }
                    Some(Ok(report)) if report.problems.is_empty() => {
                        ui.label(t.integrity_ok);
                    }
                    Some(Ok(report)) => {
                        ui.label(t.integrity_problems);
                        ScrollArea::vertical().max_height(250.0).show(ui, |ui| {
                            for problem in &report.problems {
                                ui.label(problem_text(t, problem));
                            }
                        });
                        if report.truncated {
                            ui.label(t.integrity_truncated);
                        }
                    }
                }
                ui.separator();
                close_clicked = ui.button(t.about_close).clicked();
            });

        if !open || close_clicked {
            self.app.integrity = None;
        }
    }
}
