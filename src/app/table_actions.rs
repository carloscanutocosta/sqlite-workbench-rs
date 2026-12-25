//! What the confirmations and input dialogs run once answered.

use super::{App, InputAction};

impl App {
    pub(crate) fn execute_delete_record(&mut self, table: &str, rowid: i64) {
        if let Some(db) = &self.db {
            match db.delete_record(table, rowid) {
                Ok(()) => {
                    self.toast(self.t().success.to_string());
                    self.start_data_load(self.current_page, true);
                }
                Err(e) => self.toast_db_error(&e),
            }
        }
    }

    pub(crate) fn execute_drop_table(&mut self, table: &str) {
        if let Some(db) = &self.db {
            match db.drop_table(table) {
                Ok(()) => {
                    if self.selected_table.as_deref() == Some(table) {
                        self.selected_table = None;
                        self.columns.clear();
                        self.rows.clear();
                    }
                    self.refresh_tables();
                    self.toast(self.t().success.to_string());
                }
                Err(e) => self.toast_db_error(&e),
            }
        }
    }

    pub(crate) fn execute_input_action(&mut self, action: InputAction, value: String) {
        match action {
            InputAction::RenameTable(old) => {
                if !value.trim().is_empty() {
                    if let Some(db) = &self.db {
                        match db.rename_table(&old, value.trim()) {
                            Ok(()) => {
                                if self.selected_table.as_deref() == Some(old.as_str()) {
                                    self.selected_table = Some(value.trim().to_string());
                                }
                                self.refresh_tables();
                                self.toast(self.t().success.to_string());
                            }
                            Err(e) => self.toast_db_error(&e),
                        }
                    }
                }
            }
            InputAction::ImportCsvName(csv_path) => {
                let name = value.trim().to_string();
                if !name.is_empty() {
                    if let Some(db) = &self.db {
                        match db.import_csv(&csv_path, &name) {
                            Ok(n) => {
                                self.refresh_tables();
                                self.load_table(&name);
                                self.toast(self.t().imported_summary(n));
                            }
                            Err(e) => self.toast_db_error(&e),
                        }
                    }
                }
            }
        }
    }
}
