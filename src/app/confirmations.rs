//! What deletes or rewrites data only runs after being confirmed: it is kept here
//! as a pending action, so that every interface has to ask.

use super::{App, Notice};

#[derive(Debug, Clone, PartialEq)]
pub enum PendingAction {
    /// `VACUUM`: rewrites the whole file.
    Compact,
    DropTable(String),
    DeleteRecord {
        table: String,
        rowid: i64,
    },
}

impl App {
    /// Waits for an answer before doing `action`.
    pub(crate) fn ask(&mut self, action: PendingAction) {
        if self.db.is_some() {
            self.pending = Some(action);
        }
    }

    pub(crate) fn pending_action(&self) -> Option<&PendingAction> {
        self.pending.as_ref()
    }

    pub(crate) fn cancel(&mut self) {
        self.pending = None;
    }

    pub(crate) fn confirm(&mut self) {
        match self.pending.take() {
            Some(PendingAction::Compact) => self.compact(),
            Some(PendingAction::DropTable(table)) => self.drop_table(&table),
            Some(PendingAction::DeleteRecord { table, rowid }) => self.delete_record(&table, rowid),
            None => {}
        }
    }

    fn compact(&mut self) {
        if let Some(db) = &self.db {
            match db.vacuum() {
                Ok(()) => self.notify(Notice::Vacuumed),
                Err(e) => self.notify(Notice::Database(e)),
            }
        }
    }

    fn drop_table(&mut self, table: &str) {
        if let Some(db) = &self.db {
            match db.drop_table(table) {
                Ok(()) => {
                    if self.selected_table.as_deref() == Some(table) {
                        self.selected_table = None;
                        self.columns.clear();
                        self.rows.clear();
                    }
                    self.refresh_tables();
                    self.notify(Notice::Success);
                }
                Err(e) => self.notify(Notice::Database(e)),
            }
        }
    }

    fn delete_record(&mut self, table: &str, rowid: i64) {
        if let Some(db) = &self.db {
            match db.delete_record(table, rowid) {
                Ok(()) => {
                    self.notify(Notice::Success);
                    self.start_data_load(self.current_page, true);
                }
                Err(e) => self.notify(Notice::Database(e)),
            }
        }
    }
}
