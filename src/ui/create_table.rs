//! The dialog that creates a table.

use egui::{Color32, RichText, ScrollArea, Ui};

use crate::app::{ColumnRow, FkRow, TableForm};
use crate::i18n::T;

/// Draws the form. Returns `true` when the user asks to save it.
pub(super) fn show(
    form: &mut TableForm,
    ui: &mut Ui,
    t: &'static T,
    existing_tables: &[String],
) -> bool {
    let mut save = false;

    ui.horizontal(|ui| {
        ui.label(t.table_name_title);
        ui.text_edit_singleline(&mut form.table_name);
    });

    ui.separator();
    ui.label(t.columns);

    // Header
    ui.horizontal(|ui| {
        ui.add_sized(
            [150.0, 24.0],
            egui::Label::new(RichText::new(t.col_name).strong()),
        );
        ui.add_sized(
            [110.0, 24.0],
            egui::Label::new(RichText::new(t.col_type).strong()),
        );
        ui.add_sized([30.0, 24.0], egui::Label::new(RichText::new(t.pk).strong()));
        ui.add_sized([30.0, 24.0], egui::Label::new(RichText::new(t.ai).strong()));
        ui.add_sized([30.0, 24.0], egui::Label::new(RichText::new(t.nn).strong()));
    });

    ScrollArea::vertical()
        .id_salt("col_rows")
        .max_height(220.0)
        .show(ui, |ui| {
            let mut to_remove = None;
            for (i, row) in form.columns.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.add_sized([150.0, 24.0], egui::TextEdit::singleline(&mut row.name));
                    egui::ComboBox::from_id_salt(format!("ct_{i}"))
                        .selected_text(&row.col_type)
                        .width(110.0)
                        .show_ui(ui, |ui| {
                            for tp in &["TEXT", "INTEGER", "REAL", "BLOB", "NUMERIC"] {
                                ui.selectable_value(&mut row.col_type, tp.to_string(), *tp);
                            }
                        });
                    ui.checkbox(&mut row.pk, "");
                    ui.checkbox(&mut row.ai, "");
                    ui.checkbox(&mut row.nn, "");
                    if ui
                        .small_button(RichText::new(t.remove).color(Color32::RED))
                        .clicked()
                    {
                        to_remove = Some(i);
                    }
                });
            }
            if let Some(i) = to_remove {
                form.columns.remove(i);
            }
        });

    if ui.button(t.add_column).clicked() {
        form.columns.push(ColumnRow::default());
    }

    ui.separator();
    ui.label(t.foreign_keys);

    ScrollArea::vertical()
        .id_salt("fk_rows")
        .max_height(150.0)
        .show(ui, |ui| {
            let mut to_remove = None;
            for (i, fk) in form.fks.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.add_sized(
                        [120.0, 24.0],
                        egui::TextEdit::singleline(&mut fk.from_col).hint_text(t.col_name),
                    );

                    let ref_table_display = if fk.ref_table.is_empty() {
                        "—".to_string()
                    } else {
                        fk.ref_table.clone()
                    };
                    egui::ComboBox::from_id_salt(format!("fk_tbl_{i}"))
                        .selected_text(ref_table_display)
                        .width(140.0)
                        .show_ui(ui, |ui| {
                            for tbl in existing_tables {
                                ui.selectable_value(&mut fk.ref_table, tbl.clone(), tbl);
                            }
                        });

                    ui.add_sized(
                        [100.0, 24.0],
                        egui::TextEdit::singleline(&mut fk.ref_col).hint_text("id"),
                    );
                    if ui
                        .small_button(RichText::new(t.remove).color(Color32::RED))
                        .clicked()
                    {
                        to_remove = Some(i);
                    }
                });
            }
            if let Some(i) = to_remove {
                form.fks.remove(i);
            }
        });

    if ui.button(t.add_fk).clicked() {
        form.fks.push(FkRow::default());
    }

    ui.separator();
    ui.horizontal(|ui| {
        if ui.button(t.save).clicked() {
            save = true;
        }
    });

    save
}
