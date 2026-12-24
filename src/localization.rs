use crate::db::DbError;

#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)]
pub enum Language {
    #[default]
    Pt,
    En,
}

/// Declares the catalogue struct and lets every entry be visited by its key.
macro_rules! catalogue {
    ($($key:ident),* $(,)?) => {
        #[allow(dead_code)]
        pub struct T {
            $(pub $key: &'static str,)*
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
    page_of,
    lines,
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
    restart_msg,
    load_db_first,
    enter_table_name,
    vacuum_confirm,
    vacuum_success,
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
    stats_table,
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
    processing_column,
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
}

pub const PT: T = T {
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
    page_of: "de",
    lines: "linhas",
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
    restart_msg: "Reinicie a aplicação para aplicar o novo idioma.",
    load_db_first: "Carregue uma base de dados primeiro.",
    enter_table_name: "Nome da nova tabela:",
    vacuum_confirm: "Deseja compactar a base de dados (VACUUM)?",
    vacuum_success: "A base de dados foi compactada com sucesso.",
    confirm_delete_record: "Tem a certeza que quer apagar o registo com rowid {}?",
    confirm_delete_table: "Tem a certeza que quer apagar a tabela '{}'?",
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
    rename_table_prompt: "Novo nome para a tabela:",
    stats_table: "Tabela:",
    stats_filled: "preenchidos:",
    stats_empty: "vazios:",
    stats_top_values: "top valores:",
    stats_no_data: "sem dados",
    stats_error: "Erro ao gerar estatísticas:",
    export_error: "Erro ao exportar:",
    file_loaded: "Ficheiro:",
    table_label: "Tabela:",
    select_csv_title: "Selecionar Ficheiro CSV",
    table_name_title: "Nome da Tabela",
    calculating_stats: "A calcular estatísticas...",
    processing_column: "A processar coluna:",
    op_cancelled: "Operação cancelada.",
    stats_unique: "únicos:",
    stats_min: "min:",
    stats_max: "max:",
    stats_avg: "média:",
    stats_saved: "Estatísticas exportadas para:",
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
};

pub const EN: T = T {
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
    page_of: "of",
    lines: "lines",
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
    restart_msg: "Restart the application to apply the new language.",
    load_db_first: "Please load a database first.",
    enter_table_name: "New table name:",
    vacuum_confirm: "Do you want to vacuum the database?",
    vacuum_success: "Database vacuumed successfully.",
    confirm_delete_record: "Are you sure you want to delete record with rowid {}?",
    confirm_delete_table: "Are you sure you want to delete table '{}'?",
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
    rename_table_prompt: "New name for table:",
    stats_table: "Table:",
    stats_filled: "filled:",
    stats_empty: "empty:",
    stats_top_values: "top values:",
    stats_no_data: "no data",
    stats_error: "Error generating statistics:",
    export_error: "Error exporting:",
    file_loaded: "File:",
    table_label: "Table:",
    select_csv_title: "Select CSV File",
    table_name_title: "Table Name",
    calculating_stats: "Calculating statistics...",
    processing_column: "Processing column:",
    op_cancelled: "Operation cancelled.",
    stats_unique: "unique:",
    stats_min: "min:",
    stats_max: "max:",
    stats_avg: "avg:",
    stats_saved: "Statistics exported to:",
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
};

impl T {
    /// Full sentence, in this language, for a database failure.
    pub fn db_error(&self, error: &DbError) -> String {
        match error {
            DbError::Open(detail) => fill(self.err_open, &[("detail", detail)]),
            DbError::Pragmas(detail) => fill(self.err_pragmas, &[("detail", detail)]),
            DbError::NoData => self.err_no_data.into(),
            DbError::NotUpdated => self.err_not_updated.into(),
            DbError::NotDeleted => self.err_not_deleted.into(),
            DbError::EmptyTableName => self.err_empty_table_name.into(),
            DbError::NoColumns => self.err_no_columns.into(),
            DbError::CsvNoHeaders => self.err_csv_no_headers.into(),
            DbError::NotInteger {
                column,
                col_type,
                value,
            } => fill(
                self.err_not_integer,
                &[("column", column), ("col_type", col_type), ("value", value)],
            ),
            DbError::NotNumber {
                column,
                col_type,
                value,
            } => fill(
                self.err_not_number,
                &[("column", column), ("col_type", col_type), ("value", value)],
            ),
            DbError::Csv(detail) => fill(self.err_csv, &[("detail", detail)]),
            DbError::Engine(detail) => fill(self.err_engine, &[("detail", detail)]),
        }
    }
}

// Stubs for the tests; not implemented yet.
#[allow(dead_code)]
impl T {
    /// Every key with its text in this language.
    pub fn entries(&self) -> Vec<(&'static str, &'static str)> {
        Vec::new()
    }

    pub fn page_summary(&self, _page: usize, _pages: usize, _rows: i64) -> String {
        String::new()
    }

    pub fn imported_summary(&self, _rows: usize) -> String {
        String::new()
    }

    pub fn stats_title(&self, _table: &str, _rows: i64) -> String {
        String::new()
    }

    /// A number computed by the application, with the decimal mark of the language.
    pub fn decimal(&self, _value: f64, _decimals: usize) -> String {
        String::new()
    }
}

/// Pseudolocalised copy of a catalogue: accented, longer and marked at both ends.
#[allow(dead_code)]
pub fn pseudo(_base: &T) -> &'static T {
    &EN
}

/// Replaces each `{name}` of the template in a single pass, so that braces inside a
/// value are kept as they are.
fn fill(template: &str, params: &[(&str, &str)]) -> String {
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

pub fn get(lang: &Language) -> &'static T {
    match lang {
        Language::Pt => &PT,
        Language::En => &EN,
    }
}

#[cfg(test)]
#[path = "localization_tests.rs"]
mod tests;
