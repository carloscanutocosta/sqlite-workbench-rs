//! Checks the open database without changing it.

use super::{DatabaseManager, DbError};

/// Problems listed by each check. It is also the default limit of `integrity_check`.
pub const MAX_PROBLEMS: usize = 100;

#[derive(Debug, Clone, PartialEq)]
pub enum IntegrityProblem {
    /// A message from SQLite, shown as it is.
    Engine(String),
    ForeignKey {
        table: String,
        /// Absent in `WITHOUT ROWID` tables.
        rowid: Option<i64>,
        parent: String,
    },
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct IntegrityReport {
    pub problems: Vec<IntegrityProblem>,
    /// A check reached `MAX_PROBLEMS`: there may be more.
    pub truncated: bool,
}

impl DatabaseManager {
    /// Runs `integrity_check` and `foreign_key_check`. A check that fails, as on a corrupted
    /// file, adds the message of SQLite to what was found until then.
    pub fn check_integrity(&self) -> IntegrityReport {
        let mut report = IntegrityReport::default();
        if let Err(e) = self.add_integrity_messages(&mut report) {
            report
                .problems
                .push(IntegrityProblem::Engine(e.to_string()));
        }
        if let Err(e) = self.add_foreign_key_violations(&mut report) {
            report
                .problems
                .push(IntegrityProblem::Engine(e.to_string()));
        }
        report
    }

    fn add_integrity_messages(&self, report: &mut IntegrityReport) -> rusqlite::Result<()> {
        let mut stmt = self.conn.prepare("PRAGMA integrity_check;")?;
        let mut rows = stmt.query([])?;
        let mut count = 0;
        while let Some(row) = rows.next()? {
            let message: String = row.get(0)?;
            if message == "ok" {
                continue;
            }
            report.problems.push(IntegrityProblem::Engine(message));
            count += 1;
        }
        report.truncated |= count >= MAX_PROBLEMS;
        Ok(())
    }

    fn add_foreign_key_violations(&self, report: &mut IntegrityReport) -> rusqlite::Result<()> {
        let mut stmt = self.conn.prepare("PRAGMA foreign_key_check;")?;
        let mut rows = stmt.query([])?;
        let mut count = 0;
        while let Some(row) = rows.next()? {
            if count == MAX_PROBLEMS {
                report.truncated = true;
                break;
            }
            report.problems.push(IntegrityProblem::ForeignKey {
                table: row.get(0)?,
                rowid: row.get(1)?,
                parent: row.get(2)?,
            });
            count += 1;
        }
        Ok(())
    }
}

/// Opens its own connection, so that it can run outside the interface thread.
pub fn check_integrity_of(path: &str) -> Result<IntegrityReport, DbError> {
    DatabaseManager::open(path).map(|db| db.check_integrity())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A new file under `.tmp/test`, with synthetic data only.
    fn test_file(name: &str) -> PathBuf {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".tmp/test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(name);
        let _ = std::fs::remove_file(&path);
        path
    }

    fn database(sql: &str) -> DatabaseManager {
        let db = DatabaseManager::open(":memory:").unwrap();
        db.conn.execute_batch(sql).unwrap();
        db
    }

    const ORDERS: &str = "PRAGMA foreign_keys = OFF;
        CREATE TABLE customers (id INTEGER PRIMARY KEY);
        CREATE TABLE orders (customer INTEGER REFERENCES customers(id));
        INSERT INTO customers VALUES (1);
        INSERT INTO orders (rowid, customer) VALUES (1, 1);";

    #[test]
    fn a_healthy_database_has_no_problems() {
        assert_eq!(
            database(ORDERS).check_integrity(),
            IntegrityReport::default()
        );
    }

    #[test]
    fn a_broken_foreign_key_names_the_table_and_the_row() {
        let db = database(ORDERS);
        db.conn
            .execute_batch("INSERT INTO orders (rowid, customer) VALUES (7, 99);")
            .unwrap();
        assert_eq!(
            db.check_integrity().problems,
            vec![IntegrityProblem::ForeignKey {
                table: "orders".into(),
                rowid: Some(7),
                parent: "customers".into(),
            }]
        );
    }

    #[test]
    fn a_long_list_of_broken_keys_is_cut_and_marked() {
        let db = database(ORDERS);
        db.conn
            .execute_batch(
                "WITH RECURSIVE n(i) AS (SELECT 2 UNION ALL SELECT i + 1 FROM n WHERE i < 150)
                 INSERT INTO orders (rowid, customer) SELECT i, 99 FROM n;",
            )
            .unwrap();
        let report = db.check_integrity();
        assert_eq!(report.problems.len(), MAX_PROBLEMS);
        assert!(report.truncated);
    }

    #[test]
    fn a_corrupted_database_reports_messages_from_sqlite() {
        let path = test_file("corrupted.db");
        let path = path.to_str().unwrap();
        {
            let db = DatabaseManager::open(path).unwrap();
            db.conn
                .execute_batch(
                    "PRAGMA page_size = 4096;
                     CREATE TABLE t (a TEXT);
                     WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 2000)
                     INSERT INTO t SELECT printf('value %d', i) FROM n;",
                )
                .unwrap();
        }
        // Overwrite the third page, leaving the header and the schema readable.
        let mut bytes = std::fs::read(path).unwrap();
        bytes[8192..12288].fill(0xAB);
        std::fs::write(path, bytes).unwrap();

        let report = check_integrity_of(path).unwrap();
        assert!(
            matches!(report.problems.first(), Some(IntegrityProblem::Engine(_))),
            "{report:?}"
        );
    }
}
