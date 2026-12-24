use super::*;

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
            let message = get(&lang).db_error(&error);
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
        assert_ne!(PT.db_error(&error), EN.db_error(&error), "{error:?}");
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
        let message = get(&lang).db_error(&error);
        assert!(message.contains("{value}"), "{message}");
        assert!(message.contains("{column}"), "{message}");
    }
}

/// Names between braces, sorted; an unnamed `{}` shows up as an empty name.
fn placeholders(text: &str) -> Vec<&str> {
    let mut names: Vec<&str> = text
        .split('{')
        .skip(1)
        .filter_map(|part| part.split_once('}').map(|(name, _)| name))
        .collect();
    names.sort_unstable();
    names
}

fn entry(t: &T, key: &str) -> &'static str {
    t.entries()
        .into_iter()
        .find(|(name, _)| *name == key)
        .map(|(_, text)| text)
        .unwrap_or_else(|| panic!("missing key: {key}"))
}

#[test]
fn both_languages_have_the_same_named_parameters() {
    let (pt, en) = (PT.entries(), EN.entries());
    assert!(!pt.is_empty());
    assert_eq!(pt.len(), en.len());
    for ((key, pt_text), (en_key, en_text)) in pt.into_iter().zip(en) {
        assert_eq!(key, en_key);
        assert_eq!(placeholders(pt_text), placeholders(en_text), "{key}");
        assert!(!placeholders(pt_text).contains(&""), "{key}: unnamed");
    }
}

#[test]
fn sentences_with_values_name_their_parameters() {
    let expected: [(&str, &[&str]); 13] = [
        ("confirm_delete_table", &["table"]),
        ("confirm_delete_record", &["rowid"]),
        ("rename_table_prompt", &["table"]),
        ("file_loaded", &["file"]),
        ("table_label", &["table"]),
        ("stats_filled", &["count"]),
        ("stats_empty", &["count"]),
        ("stats_unique", &["count"]),
        ("stats_min", &["value"]),
        ("stats_max", &["value"]),
        ("stats_avg", &["value"]),
        ("stats_error", &["detail"]),
        ("export_error", &["detail"]),
    ];
    for lang in [Language::Pt, Language::En] {
        for (key, params) in expected {
            let text = entry(get(&lang), key);
            assert_eq!(placeholders(text), params, "{lang:?} {key}");
        }
    }
}

#[test]
fn text_that_was_fixed_in_the_code_is_in_the_catalogue() {
    for key in [
        "theme_dark",
        "theme_light",
        "add_to_favorites",
        "sql_hint",
        "filter_sqlite",
        "filter_csv",
        "filter_all_files",
        "new_db_file",
    ] {
        assert_ne!(entry(&PT, key), entry(&EN, key), "{key}");
    }
}

#[test]
fn page_summary_agrees_with_zero_one_and_two_rows() {
    for (rows, pt, en) in [
        (0, "0 linhas", "0 rows"),
        (1, "1 linha", "1 row"),
        (2, "2 linhas", "2 rows"),
    ] {
        assert_eq!(PT.page_summary(1, 3, rows), format!("Página 1 de 3 ({pt})"));
        assert_eq!(EN.page_summary(1, 3, rows), format!("Page 1 of 3 ({en})"));
    }
}

#[test]
fn import_summary_agrees_with_zero_one_and_two_rows() {
    for (rows, pt, en) in [
        (0, "0 linhas importadas", "0 rows imported"),
        (1, "1 linha importada", "1 row imported"),
        (2, "2 linhas importadas", "2 rows imported"),
    ] {
        assert_eq!(PT.imported_summary(rows), pt);
        assert_eq!(EN.imported_summary(rows), en);
    }
}

#[test]
fn statistics_title_agrees_with_zero_one_and_two_rows() {
    for (rows, pt, en) in [
        (0, "0 linhas", "0 rows"),
        (1, "1 linha", "1 row"),
        (2, "2 linhas", "2 rows"),
    ] {
        assert_eq!(PT.stats_title("t", rows), format!("Tabela: t — {pt}"));
        assert_eq!(EN.stats_title("t", rows), format!("Table: t — {en}"));
    }
}

#[test]
fn computed_numbers_use_the_decimal_mark_of_the_language() {
    assert_eq!(PT.decimal(12.5, 1), "12,5");
    assert_eq!(EN.decimal(12.5, 1), "12.5");
    assert_eq!(PT.decimal(2.0, 4), "2,0000");
}

#[test]
fn pseudolocalisation_marks_lengthens_and_keeps_parameters() {
    let marked = pseudo(&EN).entries();
    let original = EN.entries();
    assert!(!marked.is_empty());
    assert_eq!(marked.len(), original.len());
    for ((key, text), (_, base)) in marked.into_iter().zip(original) {
        assert!(text.starts_with("[!! "), "{key}: {text}");
        assert!(text.ends_with(" !!]"), "{key}: {text}");
        assert_eq!(placeholders(text), placeholders(base), "{key}");
        assert!(
            text.chars().count() * 10 >= base.chars().count() * 14,
            "{key}: not longer"
        );
    }
    assert!(!entry(pseudo(&EN), "cancel").contains("Cancel"));
}
