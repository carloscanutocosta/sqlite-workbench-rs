//! Access to SQLite: the only module that uses `rusqlite`.

use rusqlite::Connection;
use std::path::Path;

mod data;
mod error;
mod import;
mod integrity;
mod query;
mod schema;
mod stats;

pub use error::DbError;
pub use integrity::{check_integrity_of, IntegrityProblem, IntegrityReport};

#[derive(Debug, Clone)]
pub struct ColumnDef {
    pub name: String,
    pub col_type: String,
    pub pk: bool,
    pub ai: bool,
    pub nn: bool,
}

#[derive(Debug, Clone)]
pub struct ForeignKeyDef {
    pub from_col: String,
    pub ref_table: String,
    pub ref_col: String,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ForeignKey {
    pub from_col: String,
    pub ref_table: String,
    pub ref_col: String,
}

#[derive(Debug, Clone, Default)]
pub struct FilterConfig {
    pub column: String,
    pub operator: String,
    pub value: String,
}

#[derive(Debug, Clone, Default)]
pub struct ColumnStats {
    pub total_rows: i64,
    pub non_null_count: i64,
    pub null_count: i64,
    pub unique_count: i64,
    pub min_value: Option<String>,
    pub max_value: Option<String>,
    pub avg_value: Option<f64>,
    pub top_values: Vec<(String, i64)>,
}

pub struct DatabaseManager {
    pub conn: Connection,
    pub path: String,
}

impl DatabaseManager {
    pub fn open(path: &str) -> Result<Self, DbError> {
        let conn = Connection::open(Path::new(path)).map_err(|e| DbError::Open(e.to_string()))?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .map_err(|e| DbError::Pragmas(e.to_string()))?;
        Ok(Self {
            conn,
            path: path.to_string(),
        })
    }

    fn escape(name: &str) -> String {
        format!("\"{}\"", name.replace('"', "\"\""))
    }
}

#[cfg(test)]
mod tests;
