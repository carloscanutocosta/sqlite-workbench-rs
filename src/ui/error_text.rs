//! Sentences for the failures of the data layer: the only place where a `DbError`
//! meets the catalogue, so that neither `db` nor `i18n` knows the other.

use crate::app::App;
use crate::db::DbError;
use crate::i18n::{fill, T};

/// Full sentence, in the language of the catalogue, for a database failure.
pub fn db_error(t: &T, error: &DbError) -> String {
    match error {
        DbError::Open(detail) => fill(t.err_open, &[("detail", detail)]),
        DbError::Pragmas(detail) => fill(t.err_pragmas, &[("detail", detail)]),
        DbError::NoData => t.err_no_data.into(),
        DbError::NotUpdated => t.err_not_updated.into(),
        DbError::NotDeleted => t.err_not_deleted.into(),
        DbError::EmptyTableName => t.err_empty_table_name.into(),
        DbError::NoColumns => t.err_no_columns.into(),
        DbError::CsvNoHeaders => t.err_csv_no_headers.into(),
        DbError::NotInteger {
            column,
            col_type,
            value,
        } => fill(
            t.err_not_integer,
            &[("column", column), ("col_type", col_type), ("value", value)],
        ),
        DbError::NotNumber {
            column,
            col_type,
            value,
        } => fill(
            t.err_not_number,
            &[("column", column), ("col_type", col_type), ("value", value)],
        ),
        DbError::Csv(detail) => fill(t.err_csv, &[("detail", detail)]),
        DbError::Engine(detail) => fill(t.err_engine, &[("detail", detail)]),
    }
}

impl App {
    pub(crate) fn toast_db_error(&mut self, error: &DbError) {
        self.toast_error(&db_error(self.t(), error));
    }
}

#[cfg(test)]
#[path = "error_text_tests.rs"]
mod tests;
