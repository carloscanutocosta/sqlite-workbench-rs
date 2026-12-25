//! What the application has to tell the user: codes with their parameters. The
//! interface chooses the words, the language and how long they stay.

use crate::db::DbError;

use super::App;

#[derive(Debug, Clone, PartialEq)]
pub enum Notice {
    Success,
    DatabaseEmpty,
    LoadDatabaseFirst,
    Vacuumed,
    NoDataToExport,
    Exported,
    ExportFailed(String),
    StatsSaved(String),
    Imported(usize),
    RecordUpdated,
    RecordInserted,
    Failed(String),
    Database(DbError),
}

impl App {
    pub(crate) fn notify(&mut self, notice: Notice) {
        self.notices.push(notice);
    }
}
