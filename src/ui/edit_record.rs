//! The dialog that inserts or edits a record.

use egui::{RichText, ScrollArea, Ui};

use crate::app::RecordForm;
use crate::i18n::T;

/// Draws the form. `Some(true)` asks to save it, `Some(false)` to cancel.
pub(super) fn show(form: &mut RecordForm, ui: &mut Ui, t: &'static T) -> Option<bool> {
    let mut answer = None;

    ScrollArea::vertical()
        .id_salt("edit_scroll")
        .max_height(400.0)
        .show(ui, |ui| {
            for (col, val) in form.columns.iter().zip(form.values.iter_mut()) {
                ui.label(RichText::new(col.as_str()).strong());
                ui.text_edit_singleline(val);
                ui.add_space(2.0);
            }
        });

    ui.separator();
    ui.horizontal(|ui| {
        if ui.button(t.cancel).clicked() {
            answer = Some(false);
        }
        let btn_label = if form.rowid.is_some() {
            t.save
        } else {
            t.insert
        };
        if ui.button(btn_label).clicked() {
            answer = Some(true);
        }
    });

    answer
}
