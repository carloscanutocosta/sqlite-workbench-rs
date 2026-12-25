/// Languages of the interface, saved as BCP 47 tags (ADR 0004).
#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(from = "String")]
pub enum Language {
    /// Also the fallback for a language the application does not have.
    #[default]
    #[serde(rename = "pt-PT")]
    Pt,
    #[serde(rename = "en-GB")]
    En,
}

/// Matches on the language subtag only, whatever the case or the region, so that
/// `Pt` and `En`, saved by earlier versions, are still read.
impl From<String> for Language {
    fn from(tag: String) -> Self {
        let language = tag.split('-').next().unwrap_or_default();
        if language.eq_ignore_ascii_case("en") {
            Self::En
        } else {
            Self::default()
        }
    }
}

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

pub const PT: T = T {
    decimal_mark: ',',
    app_title: "SQLite Workbench",
    db_explorer: "Explorador DB",
    new_db: "Nova DB",
    load_db: "Carregar .DB",
    import_csv: "Importar CSV",
    new_table: "Nova Tabela",
    compact_db: "Compactar DB",
    search_placeholder: "Pesquisar tabela...",
    tables: "Tabelas",
    theme: "Tema",
    rows_per_page: "Linhas por pág.:",
    no_file: "Nenhum ficheiro carregado.",
    export: "Exportar",
    new_record: "Novo Registo",
    tab_data: "Dados",
    tab_schema: "Esquema",
    tab_stats: "Estatísticas",
    tab_sql: "SQL",
    search_data_placeholder: "Pesquisar nos dados...",
    search_btn: "Pesquisar",
    clear_btn: "Limpar",
    prev: "Anterior",
    next: "Próxima",
    exec_sql: "Executar",
    tab_history: "Histórico",
    tab_favorites: "Favoritos",
    footer_author: "Autor: Carlos Canuto Costa",
    edit: "Editar",
    delete: "Apagar",
    rename: "Renomear",
    warning: "Aviso",
    error: "Erro",
    success: "Sucesso",
    confirm: "Confirmar",
    db_empty_warning: "A base de dados está vazia. Pode importar um CSV.",
    load_db_first: "Carregue uma base de dados primeiro.",
    enter_table_name: "Nome da nova tabela:",
    vacuum_confirm: "Deseja compactar a base de dados (VACUUM)?",
    vacuum_success: "A base de dados foi compactada com sucesso.",
    compact: "Compactar",
    check_integrity: "Verificar integridade",
    integrity_running: "A verificar a base de dados…",
    integrity_ok: "Não foram encontrados problemas.",
    integrity_problems: "Problemas encontrados:",
    integrity_truncated: "A lista está limitada aos primeiros problemas: pode haver mais.",
    integrity_foreign_key: "Chave estrangeira partida: a linha {rowid} da tabela «{table}» refere um registo que não existe em «{parent}».",
    integrity_foreign_key_no_rowid: "Chave estrangeira partida: uma linha da tabela «{table}» refere um registo que não existe em «{parent}».",
    confirm_delete_record: "Tem a certeza que quer apagar o registo com rowid {rowid}?",
    confirm_delete_table: "Tem a certeza que quer apagar a tabela '{table}'?",
    drop_table_warning: "Esta ação é irreversível: a tabela e todos os seus dados serão apagados.",
    delete_record_warning: "Esta ação é irreversível: o registo será apagado definitivamente.",
    record_updated: "Registo atualizado.",
    record_inserted: "Registo inserido com sucesso.",
    export_success: "Exportado!",
    no_data_export: "Não há dados para exportar nesta aba.",
    cancel: "Cancelar",
    save: "Guardar",
    insert: "Inserir",
    edit_values: "Editar Valores",
    fill_values: "Preencher Valores",
    rename_table_prompt: "Novo nome para a tabela '{table}':",
    stats_filled: "preenchidos: {count}",
    stats_empty: "vazios: {count}",
    stats_top_values: "top valores:",
    stats_no_data: "sem dados",
    stats_error: "Erro ao gerar estatísticas: {detail}",
    export_error: "Erro ao exportar: {detail}",
    file_loaded: "Ficheiro: {file}",
    table_label: "Tabela: {table}",
    select_csv_title: "Selecionar Ficheiro CSV",
    table_name_title: "Nome da Tabela",
    calculating_stats: "A calcular estatísticas...",
    op_cancelled: "Operação cancelada.",
    stats_unique: "únicos: {count}",
    stats_min: "min: {value}",
    stats_max: "max: {value}",
    stats_avg: "média: {value}",
    stats_saved: "Estatísticas exportadas para: {path}",
    create_table_title: "Criar Nova Tabela",
    columns: "Colunas",
    add_column: "+ Coluna",
    foreign_keys: "Chaves Estrangeiras",
    add_fk: "+ FK",
    col_name: "Nome",
    col_type: "Tipo",
    pk: "PK",
    nn: "NN",
    ref_table: "Tab. Ref.",
    ref_col: "Col. Ref.",
    ai: "AI",
    remove: "X",
    erd_view: "Diagrama ER",
    erd_help: "Arraste as tabelas para organizar o diagrama.",
    all_columns: "Todos",
    filter_operator: "Operador",
    language_label: "Idioma",
    export_stats: "Guardar JSON",
    open_sql_tab: "Abrir aba SQL",
    menu_file: "Ficheiro",
    menu_table: "Tabela",
    menu_settings: "Definições",
    menu_about: "Acerca de",
    about_title: "Acerca de SQLite Workbench",
    about_description:
        "Ferramenta de ambiente de trabalho para explorar e editar bases de dados SQLite.",
    about_org: "Organização",
    about_author: "Autor",
    about_version: "Versão",
    about_license: "Licença",
    about_copyright: "© 2025 NORMAXIS. Todos os direitos reservados.",
    about_repository: "Repositório",
    about_close: "Fechar",
    err_open: "Não foi possível abrir a base de dados: {detail}",
    err_pragmas: "Não foi possível configurar a base de dados: {detail}",
    err_no_data: "Não há dados para gravar.",
    err_not_updated: "Nenhum registo foi atualizado. O rowid pode ser inválido.",
    err_not_deleted: "Nenhum registo foi apagado. O rowid pode ser inválido.",
    err_empty_table_name: "O nome da tabela não pode estar vazio.",
    err_no_columns: "A tabela tem de ter pelo menos uma coluna.",
    err_csv_no_headers: "O ficheiro CSV está vazio ou não tem cabeçalhos.",
    err_not_integer:
        "A coluna «{column}» ({col_type}) espera um número inteiro, mas recebeu «{value}».",
    err_not_number: "A coluna «{column}» ({col_type}) espera um número, mas recebeu «{value}».",
    err_csv: "Erro no ficheiro CSV: {detail}",
    err_engine: "{detail}",
    schema_unavailable: "-- Esquema não disponível.",
    theme_dark: "Escuro",
    theme_light: "Claro",
    add_to_favorites: "Adicionar aos favoritos",
    sql_hint: "Consulta SQL",
    filter_sqlite: "Base de dados SQLite",
    filter_csv: "Ficheiros CSV",
    filter_all_files: "Todos os ficheiros",
    new_db_file: "nova_base.db",
    error_with_detail: "Erro: {detail}",
    page_summary: "Página {page} de {pages} ({rows})",
    rows_one: "{count} linha",
    rows_other: "{count} linhas",
    imported_one: "{count} linha importada",
    imported_other: "{count} linhas importadas",
    stats_title: "Tabela: {table} — {rows}",
};

pub const EN: T = T {
    decimal_mark: '.',
    app_title: "SQLite Workbench",
    db_explorer: "DB Explorer",
    new_db: "New DB",
    load_db: "Load .DB",
    import_csv: "Import CSV",
    new_table: "New Table",
    compact_db: "Vacuum DB",
    search_placeholder: "Search table...",
    tables: "Tables",
    theme: "Theme",
    rows_per_page: "Rows per page:",
    no_file: "No file loaded.",
    export: "Export",
    new_record: "New Record",
    tab_data: "Data",
    tab_schema: "Schema",
    tab_stats: "Statistics",
    tab_sql: "SQL",
    search_data_placeholder: "Search data...",
    search_btn: "Search",
    clear_btn: "Clear",
    prev: "Previous",
    next: "Next",
    exec_sql: "Execute",
    tab_history: "History",
    tab_favorites: "Favorites",
    footer_author: "Author: Carlos Canuto Costa",
    edit: "Edit",
    delete: "Delete",
    rename: "Rename",
    warning: "Warning",
    error: "Error",
    success: "Success",
    confirm: "Confirm",
    db_empty_warning: "The database is empty. You can import a CSV.",
    load_db_first: "Please load a database first.",
    enter_table_name: "New table name:",
    vacuum_confirm: "Do you want to vacuum the database?",
    vacuum_success: "Database vacuumed successfully.",
    compact: "Compact",
    check_integrity: "Check integrity",
    integrity_running: "Checking the database…",
    integrity_ok: "No problems were found.",
    integrity_problems: "Problems found:",
    integrity_truncated: "The list is limited to the first problems: there may be more.",
    integrity_foreign_key: "Broken foreign key: row {rowid} of table '{table}' refers to a record that does not exist in '{parent}'.",
    integrity_foreign_key_no_rowid: "Broken foreign key: a row of table '{table}' refers to a record that does not exist in '{parent}'.",
    confirm_delete_record: "Are you sure you want to delete record with rowid {rowid}?",
    confirm_delete_table: "Are you sure you want to delete table '{table}'?",
    drop_table_warning: "This cannot be undone: the table and all its data will be deleted.",
    delete_record_warning: "This cannot be undone: the record will be permanently deleted.",
    record_updated: "Record updated.",
    record_inserted: "Record inserted successfully.",
    export_success: "Exported!",
    no_data_export: "No data to export in this tab.",
    cancel: "Cancel",
    save: "Save",
    insert: "Insert",
    edit_values: "Edit Values",
    fill_values: "Fill in Values",
    rename_table_prompt: "New name for table '{table}':",
    stats_filled: "filled: {count}",
    stats_empty: "empty: {count}",
    stats_top_values: "top values:",
    stats_no_data: "no data",
    stats_error: "Error generating statistics: {detail}",
    export_error: "Error exporting: {detail}",
    file_loaded: "File: {file}",
    table_label: "Table: {table}",
    select_csv_title: "Select CSV File",
    table_name_title: "Table Name",
    calculating_stats: "Calculating statistics...",
    op_cancelled: "Operation cancelled.",
    stats_unique: "unique: {count}",
    stats_min: "min: {value}",
    stats_max: "max: {value}",
    stats_avg: "avg: {value}",
    stats_saved: "Statistics exported to: {path}",
    create_table_title: "Create New Table",
    columns: "Columns",
    add_column: "+ Column",
    foreign_keys: "Foreign Keys",
    add_fk: "+ FK",
    col_name: "Name",
    col_type: "Type",
    pk: "PK",
    nn: "NN",
    ref_table: "Ref. Table",
    ref_col: "Ref. Col.",
    ai: "AI",
    remove: "X",
    erd_view: "ER Diagram",
    erd_help: "Drag tables to organize the diagram.",
    all_columns: "All",
    filter_operator: "Operator",
    language_label: "Language",
    export_stats: "Save JSON",
    open_sql_tab: "Open SQL tab",
    menu_file: "File",
    menu_table: "Table",
    menu_settings: "Settings",
    menu_about: "About",
    about_title: "About SQLite Workbench",
    about_description: "Desktop tool for exploring and editing SQLite databases.",
    about_org: "Organisation",
    about_author: "Author",
    about_version: "Version",
    about_license: "Licence",
    about_copyright: "© 2025 NORMAXIS. All rights reserved.",
    about_repository: "Repository",
    about_close: "Close",
    err_open: "Could not open the database: {detail}",
    err_pragmas: "Could not configure the database: {detail}",
    err_no_data: "There is no data to save.",
    err_not_updated: "No record was updated. The rowid may be invalid.",
    err_not_deleted: "No record was deleted. The rowid may be invalid.",
    err_empty_table_name: "The table name cannot be empty.",
    err_no_columns: "The table must have at least one column.",
    err_csv_no_headers: "The CSV file is empty or has no headers.",
    err_not_integer: "Column '{column}' ({col_type}) expects an integer, but got '{value}'.",
    err_not_number: "Column '{column}' ({col_type}) expects a number, but got '{value}'.",
    err_csv: "CSV file error: {detail}",
    err_engine: "{detail}",
    schema_unavailable: "-- Schema not available.",
    theme_dark: "Dark",
    theme_light: "Light",
    add_to_favorites: "Add to favorites",
    sql_hint: "SQL query",
    filter_sqlite: "SQLite database",
    filter_csv: "CSV files",
    filter_all_files: "All files",
    new_db_file: "new_database.db",
    error_with_detail: "Error: {detail}",
    page_summary: "Page {page} of {pages} ({rows})",
    rows_one: "{count} row",
    rows_other: "{count} rows",
    imported_one: "{count} row imported",
    imported_other: "{count} rows imported",
    stats_title: "Table: {table} — {rows}",
};

impl T {
    pub fn page_summary(&self, page: usize, pages: usize, rows: i64) -> String {
        fill(
            self.page_summary,
            &[
                ("page", &page.to_string()),
                ("pages", &pages.to_string()),
                ("rows", &self.rows(rows)),
            ],
        )
    }

    pub fn imported_summary(&self, rows: usize) -> String {
        let template = if rows == 1 {
            self.imported_one
        } else {
            self.imported_other
        };
        fill(template, &[("count", &rows.to_string())])
    }

    pub fn stats_title(&self, table: &str, rows: i64) -> String {
        fill(
            self.stats_title,
            &[("table", table), ("rows", &self.rows(rows))],
        )
    }

    /// A number computed by the application, with the decimal mark of the language.
    pub fn decimal(&self, value: f64, decimals: usize) -> String {
        format!("{value:.decimals$}").replace('.', &self.decimal_mark.to_string())
    }

    /// In `pt-PT` and in English only 1 is singular; 0 takes the plural.
    fn rows(&self, count: i64) -> String {
        let template = if count == 1 {
            self.rows_one
        } else {
            self.rows_other
        };
        fill(template, &[("count", &count.to_string())])
    }
}

/// Pseudolocalised copy of a catalogue: accented, longer and marked at both ends.
/// Text that stays plain on screen is not coming from the catalogue.
#[cfg(any(debug_assertions, test))]
pub fn pseudo(base: &T) -> &'static T {
    Box::leak(Box::new(base.map(|text| pseudo_text(text).leak())))
}

#[cfg(any(debug_assertions, test))]
fn pseudo_text(text: &str) -> String {
    let mut in_parameter = false;
    let accented: String = text
        .chars()
        .map(|c| {
            match c {
                '{' => in_parameter = true,
                '}' => in_parameter = false,
                _ if !in_parameter => return accent(c),
                _ => {}
            }
            c
        })
        .collect();
    let padding = "~".repeat(text.chars().count() * 2 / 5 + 1);
    format!("[!! {accented}{padding} !!]")
}

/// Latin-1 only, so that the default egui fonts can draw every result.
#[cfg(any(debug_assertions, test))]
fn accent(c: char) -> char {
    const PLAIN: &str = "aeiouyAEIOUYcnCN";
    const ACCENTED: &str = "áéíóúýÁÉÍÓÚÝçñÇÑ";
    PLAIN
        .chars()
        .position(|plain| plain == c)
        .and_then(|i| ACCENTED.chars().nth(i))
        .unwrap_or(c)
}

/// Replaces each `{name}` of the template in a single pass, so that braces inside a
/// value are kept as they are.
pub fn fill(template: &str, params: &[(&str, &str)]) -> String {
    let mut out = String::new();
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        let found = params.iter().find_map(|(name, value)| {
            let after = rest[1..].strip_prefix(name)?.strip_prefix('}')?;
            Some((*value, after))
        });
        match found {
            Some((value, after)) => {
                out.push_str(value);
                rest = after;
            }
            None => {
                out.push('{');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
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
#[path = "localization_tests.rs"]
mod tests;
