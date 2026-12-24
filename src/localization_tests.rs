use super::*;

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

fn read_language(tag: &str) -> Language {
    serde_json::from_value(serde_json::Value::from(tag)).unwrap_or_else(|e| panic!("{tag:?}: {e}"))
}

#[test]
fn languages_are_saved_as_bcp_47_tags() {
    assert_eq!(serde_json::to_value(Language::Pt).unwrap(), "pt-PT");
    assert_eq!(serde_json::to_value(Language::En).unwrap(), "en-GB");
}

#[test]
fn preferences_saved_by_earlier_versions_are_kept() {
    assert_eq!(read_language("Pt"), Language::Pt);
    assert_eq!(read_language("En"), Language::En);
}

#[test]
fn tags_are_matched_by_language_whatever_the_case_or_region() {
    for tag in ["pt-PT", "pt-pt", "pt", "pt-BR"] {
        assert_eq!(read_language(tag), Language::Pt, "{tag}");
    }
    for tag in ["en-GB", "EN-gb", "en", "en-US"] {
        assert_eq!(read_language(tag), Language::En, "{tag}");
    }
}

#[test]
fn an_unknown_language_falls_back_to_portuguese_and_keeps_other_preferences() {
    #[derive(serde::Deserialize)]
    struct Preferences {
        language: Language,
        rows_per_page: usize,
    }
    for tag in ["fr-FR", "eng", ""] {
        let json = format!(r#"{{"language":"{tag}","rows_per_page":500}}"#);
        let saved: Preferences =
            serde_json::from_str(&json).unwrap_or_else(|e| panic!("{tag:?}: {e}"));
        assert_eq!(saved.language, Language::Pt, "{tag}");
        assert_eq!(saved.rows_per_page, 500);
    }
}
