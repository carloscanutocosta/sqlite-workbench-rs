//! Import of CSV files.

use super::error::{csv_error, engine};
use super::{DatabaseManager, DbError};

impl DatabaseManager {
    pub fn import_csv(&self, csv_path: &str, table_name: &str) -> Result<usize, DbError> {
        let mut rdr = csv::ReaderBuilder::new()
            .delimiter(b';')
            .from_path(csv_path)
            .map_err(csv_error)?;

        let headers: Vec<String> = rdr
            .headers()
            .map_err(csv_error)?
            .iter()
            .map(|h| h.trim().to_string())
            .collect();

        if headers.is_empty() {
            return Err(DbError::CsvNoHeaders);
        }

        let safe_table = Self::escape(table_name);
        let col_defs: Vec<String> = headers
            .iter()
            .map(|h| format!("{} TEXT", Self::escape(h)))
            .collect();
        let create_q = format!("CREATE TABLE {safe_table} ({})", col_defs.join(", "));
        self.conn.execute(&create_q, []).map_err(engine)?;

        let escaped_cols: Vec<String> = headers.iter().map(|h| Self::escape(h)).collect();
        let placeholders = vec!["?"; headers.len()].join(", ");
        let insert_q = format!(
            "INSERT INTO {safe_table} ({}) VALUES ({placeholders})",
            escaped_cols.join(", ")
        );

        let mut count = 0;
        for result in rdr.records() {
            let record = result.map_err(csv_error)?;
            let vals: Vec<&str> = record.iter().collect();
            self.conn
                .execute(&insert_q, rusqlite::params_from_iter(vals.iter()))
                .map_err(engine)?;
            count += 1;
        }
        Ok(count)
    }
}
