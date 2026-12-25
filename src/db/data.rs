//! Rows: filtering, paging and editing.

use rusqlite::params;

use super::error::engine;
use super::{DatabaseManager, DbError, FilterConfig};

impl DatabaseManager {
    fn build_where(&self, table: &str, filter: &FilterConfig) -> (String, Vec<String>) {
        if filter.value.is_empty() {
            return (String::new(), vec![]);
        }
        let valid_ops = ["=", "!=", ">", "<", ">=", "<=", "LIKE"];
        let op = if valid_ops.contains(&filter.operator.as_str()) {
            &filter.operator
        } else {
            "LIKE"
        };

        // An empty column means every column.
        if filter.column.is_empty() {
            if let Ok(cols) = self.get_columns(table) {
                let wildcard = format!("%{}%", filter.value);
                let conditions: Vec<String> = cols
                    .iter()
                    .map(|c| format!("{} LIKE ?", Self::escape(c)))
                    .collect();
                let params = vec![wildcard; cols.len()];
                return (format!(" WHERE {}", conditions.join(" OR ")), params);
            }
            return (String::new(), vec![]);
        }

        let col = Self::escape(&filter.column);
        let val = if op == "LIKE" {
            format!("%{}%", filter.value)
        } else {
            filter.value.clone()
        };
        (format!(" WHERE {col} {op} ?"), vec![val])
    }

    pub fn get_row_count(&self, table: &str, filter: &FilterConfig) -> Result<i64, DbError> {
        let safe_table = Self::escape(table);
        let (where_clause, params) = self.build_where(table, filter);
        let query = format!("SELECT COUNT(*) FROM {safe_table}{where_clause}");
        let mut stmt = self.conn.prepare(&query).map_err(engine)?;
        let count = stmt
            .query_row(rusqlite::params_from_iter(params.iter()), |row| {
                row.get::<_, i64>(0)
            })
            .map_err(engine)?;
        Ok(count)
    }

    pub fn get_table_data(
        &self,
        table: &str,
        limit: i64,
        offset: i64,
        filter: &FilterConfig,
        sort_col: Option<&str>,
        sort_asc: bool,
    ) -> Result<(Vec<String>, Vec<Vec<String>>), DbError> {
        let safe_table = Self::escape(table);
        let (where_clause, mut params) = self.build_where(table, filter);

        let order_clause = sort_col
            .map(|c| {
                format!(
                    " ORDER BY {} {}",
                    Self::escape(c),
                    if sort_asc { "ASC" } else { "DESC" }
                )
            })
            .unwrap_or_default();

        let query = format!(
            "SELECT rowid, * FROM {safe_table}{where_clause}{order_clause} LIMIT ? OFFSET ?"
        );
        params.push(limit.to_string());
        params.push(offset.to_string());

        let mut stmt = self.conn.prepare(&query).map_err(engine)?;
        let col_count = stmt.column_count();
        let col_names: Vec<String> = stmt.column_names().map(|s| s.to_string()).collect();

        let rows: Vec<Vec<String>> = stmt
            .query_map(rusqlite::params_from_iter(params.iter()), |row| {
                let mut vals = Vec::with_capacity(col_count);
                for i in 0..col_count {
                    let v: String = match row.get_ref(i) {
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

    pub fn insert_record(&self, table: &str, data: &[(String, String)]) -> Result<(), DbError> {
        if data.is_empty() {
            return Err(DbError::NoData);
        }
        self.validate_data(table, data)?;
        let safe_table = Self::escape(table);
        let cols: Vec<String> = data.iter().map(|(c, _)| Self::escape(c)).collect();
        let placeholders: Vec<&str> = vec!["?"; data.len()];
        let vals: Vec<&str> = data.iter().map(|(_, v)| v.as_str()).collect();
        let query = format!(
            "INSERT INTO {safe_table} ({}) VALUES ({})",
            cols.join(", "),
            placeholders.join(", ")
        );
        self.conn
            .execute(&query, rusqlite::params_from_iter(vals.iter()))
            .map_err(engine)?;
        Ok(())
    }

    pub fn update_record(
        &self,
        table: &str,
        rowid: i64,
        data: &[(String, String)],
    ) -> Result<(), DbError> {
        if data.is_empty() {
            return Err(DbError::NoData);
        }
        self.validate_data(table, data)?;
        let safe_table = Self::escape(table);
        let set_parts: Vec<String> = data
            .iter()
            .map(|(c, _)| format!("{} = ?", Self::escape(c)))
            .collect();
        let mut vals: Vec<String> = data.iter().map(|(_, v)| v.clone()).collect();
        vals.push(rowid.to_string());
        let query = format!(
            "UPDATE {safe_table} SET {} WHERE rowid = ?",
            set_parts.join(", ")
        );
        let affected = self
            .conn
            .execute(&query, rusqlite::params_from_iter(vals.iter()))
            .map_err(engine)?;
        if affected == 0 {
            return Err(DbError::NotUpdated);
        }
        Ok(())
    }

    pub fn delete_record(&self, table: &str, rowid: i64) -> Result<(), DbError> {
        let query = format!("DELETE FROM {} WHERE rowid = ?", Self::escape(table));
        let affected = self.conn.execute(&query, params![rowid]).map_err(engine)?;
        if affected == 0 {
            return Err(DbError::NotDeleted);
        }
        Ok(())
    }

    fn validate_data(&self, table: &str, data: &[(String, String)]) -> Result<(), DbError> {
        let types = self.get_column_types(table).unwrap_or_default();
        for (col, val) in data {
            if val.is_empty() {
                continue;
            }
            if let Some((_, dtype)) = types.iter().find(|(c, _)| c == col) {
                let up = dtype.to_uppercase();
                if up.contains("INT") {
                    val.parse::<i64>().map_err(|_| DbError::NotInteger {
                        column: col.clone(),
                        col_type: dtype.clone(),
                        value: val.clone(),
                    })?;
                } else if ["REAL", "FLOAT", "DOUBLE", "DECIMAL", "NUMERIC"]
                    .iter()
                    .any(|t| up.contains(t))
                {
                    val.parse::<f64>().map_err(|_| DbError::NotNumber {
                        column: col.clone(),
                        col_type: dtype.clone(),
                        value: val.clone(),
                    })?;
                }
            }
        }
        Ok(())
    }
}
