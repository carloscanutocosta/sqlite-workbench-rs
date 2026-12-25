use std::path::Path;

use super::{ActiveTab, App, InputAction, InputDialog, Notice};
use crate::db::DatabaseManager;
use crate::ui::{EditRecordDialog, ErdWindow};

impl App {
    /// Creates an empty database, replacing the file if there is one.
    pub(crate) fn create_database(&mut self, path: &Path) {
        if path.exists() {
            if let Err(e) = std::fs::remove_file(path) {
                self.notify(Notice::Failed(e.to_string()));
                return;
            }
        }
        let path_str = path.to_string_lossy().to_string();
        match DatabaseManager::open(&path_str) {
            Ok(db) => {
                self.db = Some(db);
                self.db_path = path_str;
                self.integrity = None;
                self.selected_table = None;
                self.columns.clear();
                self.rows.clear();
                self.schema_text = None;
                self.tables.clear();
                self.notify(Notice::Success);
            }
            Err(e) => self.notify(Notice::Database(e)),
        }
    }

    pub(crate) fn open_database(&mut self, path: &Path) {
        let path_str = path.to_string_lossy().to_string();
        match DatabaseManager::open(&path_str) {
            Ok(db) => {
                self.db = Some(db);
                self.db_path = path_str;
                self.integrity = None;
                self.selected_table = None;
                self.columns.clear();
                self.rows.clear();
                self.schema_text = None;
                self.refresh_tables();
                if self.tables.is_empty() {
                    self.notify(Notice::DatabaseEmpty);
                }
            }
            Err(e) => self.notify(Notice::Database(e)),
        }
    }

    /// Whether a CSV can be imported now; says why not.
    pub(crate) fn ready_to_import(&mut self) -> bool {
        if self.db.is_none() {
            self.notify(Notice::LoadDatabaseFirst);
        }
        self.db.is_some()
    }

    /// Asks for the name of the table that will receive the CSV.
    pub(crate) fn start_csv_import(&mut self, path: &Path) {
        if self.ready_to_import() {
            self.input_dialog = Some(InputDialog {
                value: String::new(),
                action: InputAction::ImportCsvName(path.to_string_lossy().to_string()),
            });
        }
    }

    pub(crate) fn do_vacuum(&mut self) {
        if let Some(db) = &self.db {
            match db.vacuum() {
                Ok(()) => self.notify(Notice::Vacuumed),
                Err(e) => self.notify(Notice::Database(e)),
            }
        }
    }

    pub(crate) fn open_create_table_dialog(&mut self) {
        use crate::ui::CreateTableDialog;
        self.create_table_dialog = Some(CreateTableDialog::new());
    }

    pub(crate) fn open_erd(&mut self) {
        if let Some(db) = &self.db {
            let tables: Vec<(String, Vec<String>, Vec<crate::db::ForeignKey>)> = self
                .tables
                .iter()
                .map(|t| {
                    let cols = db.get_columns(t).unwrap_or_default();
                    let fks = db.get_foreign_keys(t).unwrap_or_default();
                    (t.clone(), cols, fks)
                })
                .collect();
            self.erd_window = Some(ErdWindow::new(tables));
        }
    }

    pub(crate) fn open_insert_dialog(&mut self) {
        let cols: Vec<String> = self.columns.iter().skip(1).cloned().collect();
        self.edit_dialog = Some(EditRecordDialog::for_insert(cols));
    }

    pub(crate) fn open_edit_dialog(&mut self, rowid: i64, vals: Vec<String>) {
        let cols: Vec<String> = self.columns.iter().skip(1).cloned().collect();
        let values: Vec<String> = vals.into_iter().skip(1).collect();
        self.edit_dialog = Some(EditRecordDialog::for_edit(rowid, cols, values));
    }

    pub(crate) fn run_query(&mut self) {
        if self.db.is_none() {
            self.notify(Notice::LoadDatabaseFirst);
            return;
        }
        let query = self.sql_input.trim().to_string();
        if query.is_empty() {
            return;
        }

        self.sql_error = None;
        self.sql_columns.clear();
        self.sql_rows.clear();

        match self.db.as_ref().unwrap().execute_query(&query) {
            Ok((cols, rows)) => {
                self.sql_columns = cols;
                self.sql_rows = rows;
                self.push_history(&query);
                let up = query.to_uppercase();
                if up.starts_with("CREATE") || up.starts_with("DROP") || up.starts_with("ALTER") {
                    self.refresh_tables();
                }
            }
            Err(e) => self.sql_error = Some(e),
        }
    }

    /// The columns and rows the active tab would export.
    fn visible_data(&self) -> (&[String], &[Vec<String>]) {
        match self.active_tab {
            ActiveTab::Sql => (&self.sql_columns, &self.sql_rows),
            _ => (&self.columns, &self.rows),
        }
    }

    /// Whether there is anything to export; says so when there is not.
    pub(crate) fn ready_to_export(&mut self) -> bool {
        let empty = self.visible_data().1.is_empty();
        if empty {
            self.notify(Notice::NoDataToExport);
        }
        !empty
    }

    /// Writes JSON if the name ends in `.json`, CSV otherwise.
    pub(crate) fn export_data(&mut self, path: &Path) {
        if !self.ready_to_export() {
            return;
        }
        let (cols, rows) = self.visible_data();
        let p_str = path.to_string_lossy().to_string();
        // The first column of the data tab is the rowid, which is not data.
        let skip = if matches!(self.active_tab, ActiveTab::Data) {
            1
        } else {
            0
        };
        let display_cols: Vec<&String> = cols.iter().skip(skip).collect();
        let result = if p_str.to_lowercase().ends_with(".json") {
            self.export_json(&p_str, &display_cols, rows, skip)
        } else {
            self.export_csv(&p_str, &display_cols, rows, skip)
        };
        match result {
            Ok(()) => self.notify(Notice::Exported),
            Err(e) => self.notify(Notice::ExportFailed(e)),
        }
    }

    fn export_csv(
        &self,
        path: &str,
        cols: &[&String],
        rows: &[Vec<String>],
        skip: usize,
    ) -> Result<(), String> {
        let mut wtr = csv::WriterBuilder::new()
            .delimiter(b';')
            .from_path(path)
            .map_err(|e| e.to_string())?;
        wtr.write_record(cols.iter().map(|c| c.as_str()))
            .map_err(|e| e.to_string())?;
        for row in rows {
            let vals: Vec<&str> = row.iter().skip(skip).map(String::as_str).collect();
            wtr.write_record(&vals).map_err(|e| e.to_string())?;
        }
        wtr.flush().map_err(|e| e.to_string())?;
        Ok(())
    }

    fn export_json(
        &self,
        path: &str,
        cols: &[&String],
        rows: &[Vec<String>],
        skip: usize,
    ) -> Result<(), String> {
        let data: Vec<serde_json::Value> = rows
            .iter()
            .map(|row| {
                let obj: serde_json::Map<String, serde_json::Value> = cols
                    .iter()
                    .zip(row.iter().skip(skip))
                    .map(|(c, v)| (c.to_string(), serde_json::Value::String(v.clone())))
                    .collect();
                serde_json::Value::Object(obj)
            })
            .collect();
        let s = serde_json::to_string_pretty(&data).map_err(|e| e.to_string())?;
        std::fs::write(path, s).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub(crate) fn export_stats(&mut self, path: &Path) {
        let Some(data) = &self.stats_export_data else {
            return;
        };
        let obj: serde_json::Map<String, serde_json::Value> = data
            .iter()
            .map(|(col, s)| {
                let top_values: Vec<serde_json::Value> = s
                    .top_values
                    .iter()
                    .map(|(v, c)| serde_json::json!({"value": v, "count": c}))
                    .collect();
                let v = serde_json::json!({
                    "non_null_count": s.non_null_count,
                    "null_count": s.null_count,
                    "unique_count": s.unique_count,
                    "min_value": s.min_value,
                    "max_value": s.max_value,
                    "avg_value": s.avg_value,
                    "top_values": top_values,
                });
                (col.clone(), v)
            })
            .collect();
        let written = serde_json::to_string_pretty(&obj)
            .map_err(|e| e.to_string())
            .and_then(|s| std::fs::write(path, s).map_err(|e| e.to_string()));
        match written {
            Ok(()) => self.notify(Notice::StatsSaved(path.display().to_string())),
            Err(e) => self.notify(Notice::Failed(e)),
        }
    }
}
