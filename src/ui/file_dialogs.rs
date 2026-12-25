//! The system file windows: they choose a path and hand it to the application.

use super::Gui;

impl Gui {
    pub(crate) fn choose_new_database(&mut self) {
        let path = rfd::FileDialog::new()
            .add_filter(self.t().filter_sqlite, &["db", "sqlite", "sqlite3"])
            .set_file_name(self.t().new_db_file)
            .save_file();
        if let Some(p) = path {
            self.app.create_database(&p);
        }
    }

    pub(crate) fn choose_database(&mut self) {
        let path = rfd::FileDialog::new()
            .add_filter(self.t().filter_sqlite, &["db", "sqlite", "sqlite3"])
            .add_filter(self.t().filter_all_files, &["*"])
            .pick_file();
        if let Some(p) = path {
            self.app.open_database(&p);
        }
    }

    pub(crate) fn choose_csv(&mut self) {
        if !self.app.ready_to_import() {
            return;
        }
        let path = rfd::FileDialog::new()
            .add_filter(self.t().filter_csv, &["csv"])
            .add_filter(self.t().filter_all_files, &["*"])
            .set_title(self.t().select_csv_title)
            .pick_file();
        if let Some(p) = path {
            self.app.start_csv_import(&p);
        }
    }

    pub(crate) fn choose_export_file(&mut self) {
        if !self.app.ready_to_export() {
            return;
        }
        let base = self
            .app
            .selected_table
            .clone()
            .unwrap_or_else(|| "export".to_string());
        let path = rfd::FileDialog::new()
            .add_filter("CSV", &["csv"])
            .add_filter("JSON", &["json"])
            .set_file_name(format!("{base}_export.csv"))
            .save_file();
        if let Some(p) = path {
            self.app.export_data(&p);
        }
    }

    pub(crate) fn choose_stats_file(&mut self, table: &str) {
        if self.app.stats_export_data.is_none() {
            return;
        }
        let path = rfd::FileDialog::new()
            .add_filter("JSON", &["json"])
            .set_file_name(format!("stats_{table}.json"))
            .save_file();
        if let Some(p) = path {
            self.app.export_stats(&p);
        }
    }
}
