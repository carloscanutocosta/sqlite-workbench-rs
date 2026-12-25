//! Statements run on the whole database.

use super::error::engine;
use super::{DatabaseManager, DbError};

impl DatabaseManager {
    pub fn execute_query(&self, query: &str) -> Result<(Vec<String>, Vec<Vec<String>>), DbError> {
        let mut stmt = self.conn.prepare(query).map_err(engine)?;
        let col_count = stmt.column_count();
        let col_names: Vec<String> = stmt.column_names().map(|s| s.to_string()).collect();
        if col_names.is_empty() {
            drop(stmt);
            self.conn.execute(query, []).map_err(engine)?;
            return Ok((vec![], vec![]));
        }
        let rows: Vec<Vec<String>> = stmt
            .query_map([], |row| {
                let mut vals = Vec::with_capacity(col_count);
                for i in 0..col_count {
                    let v = match row.get_ref(i) {
                        Ok(rusqlite::types::ValueRef::Null) => String::from("NULL"),
                        Ok(rusqlite::types::ValueRef::Integer(n)) => n.to_string(),
                        Ok(rusqlite::types::ValueRef::Real(f)) => f.to_string(),
                        Ok(rusqlite::types::ValueRef::Text(t)) => {
                            String::from_utf8_lossy(t).into_owned()
                        }
                        Ok(rusqlite::types::ValueRef::Blob(_)) => String::from("[BLOB]"),
                        Err(_) => String::new(),
                    };
                    vals.push(v);
                }
                Ok(vals)
            })
            .map_err(engine)?
            .filter_map(|r| r.ok())
            .collect();
        Ok((col_names, rows))
    }

    pub fn vacuum(&self) -> Result<(), DbError> {
        self.conn.execute_batch("VACUUM;").map_err(engine)
    }
}
