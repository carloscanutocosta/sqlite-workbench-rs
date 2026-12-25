/// Database failure: a stable code with its parameters. The interface translates it.
#[derive(Debug, Clone, PartialEq)]
pub enum DbError {
    Open(String),
    Pragmas(String),
    NoData,
    NotUpdated,
    NotDeleted,
    EmptyTableName,
    NoColumns,
    CsvNoHeaders,
    NotInteger {
        column: String,
        col_type: String,
        value: String,
    },
    NotNumber {
        column: String,
        col_type: String,
        value: String,
    },
    Csv(String),
    Engine(String),
}

pub(super) fn engine(e: impl std::fmt::Display) -> DbError {
    DbError::Engine(e.to_string())
}

pub(super) fn csv_error(e: csv::Error) -> DbError {
    DbError::Csv(e.to_string())
}
