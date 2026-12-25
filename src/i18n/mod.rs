//! Languages and catalogue of the texts of the interface (ADR 0004).

mod en;
mod format;
mod language;
#[cfg(any(debug_assertions, test))]
mod pseudo;
mod pt;

pub use en::EN;
pub use format::fill;
pub use language::Language;
#[cfg(any(debug_assertions, test))]
pub use pseudo::pseudo;
pub use pt::PT;

/// Declares the catalogue struct, so that every entry can be visited by its key.
macro_rules! catalogue {
    ($($key:ident),* $(,)?) => {
        #[allow(dead_code)]
        pub struct T {
            /// Not a text: kept out of the entries and of the pseudolocale.
            pub decimal_mark: char,
            $(pub $key: &'static str,)*
        }

        impl T {
            /// Every key with its text in this language.
            #[cfg(test)]
            pub fn entries(&self) -> Vec<(&'static str, &'static str)> {
                vec![$((stringify!($key), self.$key),)*]
            }

            #[cfg(any(debug_assertions, test))]
            fn map(&self, change: impl Fn(&str) -> &'static str) -> T {
                T {
                    decimal_mark: self.decimal_mark,
                    $($key: change(self.$key),)*
                }
            }
        }
    };
}

catalogue! {
    app_title,
    db_explorer,
    new_db,
    load_db,
    import_csv,
    new_table,
    compact_db,
    search_placeholder,
    tables,
    theme,
    rows_per_page,
    no_file,
    export,
    new_record,
    tab_data,
    tab_schema,
    tab_stats,
    tab_sql,
    search_data_placeholder,
    search_btn,
    clear_btn,
    prev,
    next,
    exec_sql,
    tab_history,
    tab_favorites,
    footer_author,
    edit,
    delete,
    rename,
    warning,
    error,
    success,
    confirm,
    db_empty_warning,
    load_db_first,
    enter_table_name,
    vacuum_confirm,
    compact,
    vacuum_success,
    check_integrity,
    integrity_running,
    integrity_ok,
    integrity_problems,
    integrity_truncated,
    integrity_foreign_key,
    integrity_foreign_key_no_rowid,
    confirm_delete_record,
    confirm_delete_table,
    drop_table_warning,
    delete_record_warning,
    record_updated,
    record_inserted,
    export_success,
    no_data_export,
    cancel,
    save,
    insert,
    edit_values,
    fill_values,
    rename_table_prompt,
    stats_filled,
    stats_empty,
    stats_top_values,
    stats_no_data,
    stats_error,
    export_error,
    file_loaded,
    table_label,
    select_csv_title,
    table_name_title,
    calculating_stats,
    op_cancelled,
    stats_unique,
    stats_min,
    stats_max,
    stats_avg,
    stats_saved,
    create_table_title,
    columns,
    add_column,
    foreign_keys,
    add_fk,
    col_name,
    col_type,
    pk,
    nn,
    ref_table,
    ref_col,
    ai,
    remove,
    erd_view,
    erd_help,
    all_columns,
    filter_operator,
    language_label,
    export_stats,
    open_sql_tab,
    menu_file,
    menu_table,
    menu_settings,
    menu_about,
    about_title,
    about_description,
    about_org,
    about_author,
    about_version,
    about_license,
    about_copyright,
    about_repository,
    about_close,
    err_open,
    err_pragmas,
    err_no_data,
    err_not_updated,
    err_not_deleted,
    err_empty_table_name,
    err_no_columns,
    err_csv_no_headers,
    err_not_integer,
    err_not_number,
    err_csv,
    err_engine,
    schema_unavailable,
    theme_dark,
    theme_light,
    add_to_favorites,
    sql_hint,
    filter_sqlite,
    filter_csv,
    filter_all_files,
    new_db_file,
    error_with_detail,
    page_summary,
    rows_one,
    rows_other,
    imported_one,
    imported_other,
    stats_title,
}

/// The catalogue of a language. In debug builds, the `SQLITE_WORKBENCH_PSEUDO`
/// environment variable replaces it with its pseudolocalised copy.
pub fn get(lang: &Language) -> &'static T {
    let catalogue = match lang {
        Language::Pt => &PT,
        Language::En => &EN,
    };
    #[cfg(debug_assertions)]
    if std::env::var_os("SQLITE_WORKBENCH_PSEUDO").is_some() {
        static PSEUDO: std::sync::OnceLock<[&'static T; 2]> = std::sync::OnceLock::new();
        let both = PSEUDO.get_or_init(|| [pseudo(&PT), pseudo(&EN)]);
        return both[usize::from(*lang == Language::En)];
    }
    catalogue
}

#[cfg(test)]
mod tests;
