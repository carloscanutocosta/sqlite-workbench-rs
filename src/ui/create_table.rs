//! The dialog that creates a table.

use egui::{Color32, RichText, ScrollArea, Ui};

use crate::db::{ColumnDef, ForeignKeyDef};
use crate::i18n::T;

pub struct ColumnRow {
    pub name: String,
    pub col_type: String,
    pub pk: bool,
    pub ai: bool,
    pub nn: bool,
}

impl Default for ColumnRow {
    fn default() -> Self {
        Self {
            name: String::new(),
            col_type: "TEXT".into(),
            pk: false,
            ai: false,
            nn: false,
        }
    }
}

pub struct FkRow {
    pub from_col: String,
    pub ref_table: String,
    pub ref_col: String,
}

pub struct CreateTableDialog {
    pub table_name: String,
    pub columns: Vec<ColumnRow>,
    pub fks: Vec<FkRow>,
}

impl CreateTableDialog {
    pub fn new() -> Self {
        let mut d = Self {
            table_name: String::new(),
            columns: vec![],
            fks: vec![],
        };
        d.columns.push(ColumnRow {
            name: "id".into(),
            col_type: "INTEGER".into(),
            pk: true,
            ai: true,
            nn: false,
        });
        d
    }

    /// Returns Some((name, cols, fks)) when user clicks Save.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        t: &'static T,
        existing_tables: &[String],
    ) -> Option<(String, Vec<ColumnDef>, Vec<ForeignKeyDef>)> {
        let mut result = None;

        ui.horizontal(|ui| {
            ui.label(t.table_name_title);
            ui.text_edit_singleline(&mut self.table_name);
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
                for (i, row) in self.columns.iter_mut().enumerate() {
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
                    self.columns.remove(i);
                }
            });

        if ui.button(t.add_column).clicked() {
            self.columns.push(ColumnRow::default());
        }

        ui.separator();
        ui.label(t.foreign_keys);

        ScrollArea::vertical()
            .id_salt("fk_rows")
            .max_height(150.0)
            .show(ui, |ui| {
                let mut to_remove = None;
                for (i, fk) in self.fks.iter_mut().enumerate() {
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
                    self.fks.remove(i);
                }
            });

        if ui.button(t.add_fk).clicked() {
            self.fks.push(FkRow {
                from_col: String::new(),
                ref_table: String::new(),
                ref_col: "id".into(),
            });
        }

        ui.separator();
        ui.horizontal(|ui| {
            if ui.button(t.save).clicked() && !self.table_name.trim().is_empty() {
                let cols: Vec<ColumnDef> = self
                    .columns
                    .iter()
                    .map(|r| ColumnDef {
                        name: r.name.clone(),
                        col_type: r.col_type.clone(),
                        pk: r.pk,
                        ai: r.ai,
                        nn: r.nn,
                    })
                    .collect();
                let fks: Vec<ForeignKeyDef> = self
                    .fks
                    .iter()
                    .filter(|f| !f.from_col.is_empty() && !f.ref_table.is_empty())
                    .map(|f| ForeignKeyDef {
                        from_col: f.from_col.clone(),
                        ref_table: f.ref_table.clone(),
                        ref_col: f.ref_col.clone(),
                    })
                    .collect();
                result = Some((self.table_name.trim().to_string(), cols, fks));
            }
        });

        result
    }
}
