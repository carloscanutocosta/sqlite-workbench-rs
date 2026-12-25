//! The dialog that inserts or edits a record.

use egui::{RichText, ScrollArea, Ui};

use crate::i18n::T;

pub struct EditRecordDialog {
    pub rowid: Option<i64>,
    pub columns: Vec<String>,
    pub values: Vec<String>,
}

impl EditRecordDialog {
    pub fn for_insert(columns: Vec<String>) -> Self {
        let values = vec![String::new(); columns.len()];
        Self {
            rowid: None,
            columns,
            values,
        }
    }

    pub fn for_edit(rowid: i64, columns: Vec<String>, values: Vec<String>) -> Self {
        Self {
            rowid: Some(rowid),
            columns,
            values,
        }
    }

    /// Returns Some(pairs) when user clicks Save/Insert.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        t: &'static T,
    ) -> Option<Result<Vec<(String, String)>, ()>> {
        let mut result = None;

        ScrollArea::vertical()
            .id_salt("edit_scroll")
            .max_height(400.0)
            .show(ui, |ui| {
                for (col, val) in self.columns.iter().zip(self.values.iter_mut()) {
                    ui.label(RichText::new(col.as_str()).strong());
                    ui.text_edit_singleline(val);
                    ui.add_space(2.0);
                }
            });

        ui.separator();
        ui.horizontal(|ui| {
            if ui.button(t.cancel).clicked() {
                result = Some(Err(()));
            }
            let btn_label = if self.rowid.is_some() {
                t.save
            } else {
                t.insert
            };
            if ui.button(btn_label).clicked() {
                let pairs: Vec<(String, String)> = self
                    .columns
                    .iter()
                    .cloned()
                    .zip(self.values.iter().cloned())
                    .collect();
                result = Some(Ok(pairs));
            }
        });

        result
    }
}
