use super::db_error;
use crate::db::DbError;
use crate::localization::{get, Language, EN, PT};

/// Every variant, with the parameters its sentence has to show.
fn cases() -> Vec<(DbError, Vec<&'static str>)> {
    let wrong_type = || ("age".to_string(), "INTEGER".to_string(), "ten".to_string());
    let (column, col_type, value) = wrong_type();
    let not_integer = DbError::NotInteger {
        column,
        col_type,
        value,
    };
    let (column, col_type, value) = wrong_type();
    let not_number = DbError::NotNumber {
        column,
        col_type,
        value,
    };
    vec![
        (DbError::Open("detail".into()), vec!["detail"]),
        (DbError::Pragmas("detail".into()), vec!["detail"]),
        (DbError::NoData, vec![]),
        (DbError::NotUpdated, vec![]),
        (DbError::NotDeleted, vec![]),
        (DbError::EmptyTableName, vec![]),
        (DbError::NoColumns, vec![]),
        (DbError::CsvNoHeaders, vec![]),
        (not_integer, vec!["age", "INTEGER", "ten"]),
        (not_number, vec!["age", "INTEGER", "ten"]),
        (DbError::Csv("detail".into()), vec!["detail"]),
        (DbError::Engine("detail".into()), vec!["detail"]),
    ]
}

#[test]
fn every_database_error_has_a_sentence_with_its_parameters() {
    for lang in [Language::Pt, Language::En] {
        for (error, params) in cases() {
            let message = db_error(get(&lang), &error);
            assert!(!message.is_empty(), "{lang:?} {error:?}");
            assert!(!message.contains(['{', '}']), "{lang:?} {message}");
            for param in params {
                assert!(message.contains(param), "{lang:?} {message}");
            }
        }
    }
}

#[test]
fn own_database_errors_are_translated() {
    for (error, _) in cases() {
        // Engine and CSV details come from the libraries and are shown as they are.
        if matches!(error, DbError::Engine(_) | DbError::Csv(_)) {
            continue;
        }
        assert_ne!(db_error(&PT, &error), db_error(&EN, &error), "{error:?}");
    }
}

#[test]
fn parameter_values_are_not_expanded_again() {
    let error = DbError::NotInteger {
        column: "{value}".into(),
        col_type: "INTEGER".into(),
        value: "{column}".into(),
    };
    for lang in [Language::Pt, Language::En] {
        let message = db_error(get(&lang), &error);
        assert!(message.contains("{value}"), "{message}");
        assert!(message.contains("{column}"), "{message}");
    }
}
