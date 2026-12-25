//! Tables, columns and keys: reading and changing the structure.

use rusqlite::{params, Result as SqlResult};

use super::error::engine;
use super::{ColumnDef, DatabaseManager, DbError, ForeignKey, ForeignKeyDef};

impl DatabaseManager {
    pub fn get_tables(&self) -> Result<Vec<String>, DbError> {
        let mut stmt = self
            .conn
            .prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name;")
            .map_err(engine)?;
        let tables = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(engine)?
            .filter_map(|r| r.ok())
            .collect();
        Ok(tables)
    }

    pub fn get_columns(&self, table: &str) -> Result<Vec<String>, DbError> {
        let mut stmt = self
            .conn
            .prepare(&format!(
                "PRAGMA table_info('{}')",
                table.replace('\'', "''")
            ))
            .map_err(engine)?;
        let cols = stmt
            .query_map([], |row| row.get::<_, String>(1))
            .map_err(engine)?
            .filter_map(|r| r.ok())
            .collect();
        Ok(cols)
    }

    pub fn get_column_types(&self, table: &str) -> Result<Vec<(String, String)>, DbError> {
        let mut stmt = self
            .conn
            .prepare(&format!(
                "PRAGMA table_info('{}')",
                table.replace('\'', "''")
            ))
            .map_err(engine)?;
        let pairs = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(1)?, row.get::<_, String>(2)?))
            })
            .map_err(engine)?
            .filter_map(|r| r.ok())
            .collect();
        Ok(pairs)
    }

    pub fn get_foreign_keys(&self, table: &str) -> Result<Vec<ForeignKey>, DbError> {
        let mut stmt = self
            .conn
            .prepare(&format!(
                "PRAGMA foreign_key_list('{}');",
                table.replace('\'', "''")
            ))
            .map_err(engine)?;
        let fks = stmt
            .query_map([], |row| {
                Ok(ForeignKey {
                    from_col: row.get::<_, String>(3)?,
                    ref_table: row.get::<_, String>(2)?,
                    ref_col: row.get::<_, String>(4)?,
                })
            })
            .map_err(engine)?
            .filter_map(|r| r.ok())
            .collect();
        Ok(fks)
    }

    pub fn get_table_schema(&self, table: &str) -> Option<String> {
        let result: SqlResult<Option<String>> = self.conn.query_row(
            "SELECT sql FROM sqlite_master WHERE type='table' AND name=?;",
            params![table],
            |row| row.get(0),
        );
        result.ok().flatten()
    }

    pub fn create_table(
        &self,
        name: &str,
        cols: &[ColumnDef],
        fks: &[ForeignKeyDef],
    ) -> Result<(), DbError> {
        if name.trim().is_empty() {
            return Err(DbError::EmptyTableName);
        }
        if cols.is_empty() {
            return Err(DbError::NoColumns);
        }
        let safe_name = Self::escape(name);
        let mut defs: Vec<String> = cols
            .iter()
            .map(|c| {
                let mut def = format!("{} {}", Self::escape(&c.name), c.col_type);
                if c.pk {
                    def.push_str(" PRIMARY KEY");
                }
                if c.ai {
                    def.push_str(" AUTOINCREMENT");
                }
                if c.nn {
                    def.push_str(" NOT NULL");
                }
                def
            })
            .collect();
        for fk in fks {
            defs.push(format!(
                "FOREIGN KEY ({}) REFERENCES {} ({})",
                Self::escape(&fk.from_col),
                Self::escape(&fk.ref_table),
                Self::escape(&fk.ref_col),
            ));
        }
        let query = format!("CREATE TABLE {safe_name} ({})", defs.join(", "));
        self.conn.execute(&query, []).map_err(engine)?;
        Ok(())
    }

    pub fn rename_table(&self, old: &str, new: &str) -> Result<(), DbError> {
        let query = format!(
            "ALTER TABLE {} RENAME TO {}",
            Self::escape(old),
            Self::escape(new)
        );
        self.conn.execute(&query, []).map_err(engine)?;
        Ok(())
    }

    pub fn drop_table(&self, name: &str) -> Result<(), DbError> {
        let query = format!("DROP TABLE {}", Self::escape(name));
        self.conn.execute(&query, []).map_err(engine)?;
        Ok(())
    }
}
