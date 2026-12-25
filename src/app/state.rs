use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

use crate::db::{ColumnStats, DatabaseManager, DbError, FilterConfig};
use crate::i18n::Language;
use crate::ui::{CreateTableDialog, EditRecordDialog, ErdWindow};

pub const SQL_KEYWORDS: &[&str] = &[
    "SELECT", "FROM", "WHERE", "INSERT", "INTO", "VALUES", "UPDATE", "SET", "DELETE", "CREATE",
    "TABLE", "DROP", "ALTER", "INDEX", "VIEW", "TRIGGER", "AND", "OR", "NOT", "NULL", "IS", "IN",
    "BETWEEN", "LIKE", "LIMIT", "OFFSET", "ORDER", "BY", "GROUP", "HAVING", "JOIN", "ON", "AS",
    "DISTINCT", "CASE", "WHEN", "THEN", "ELSE", "END", "PRAGMA",
];

#[derive(Serialize, Deserialize, Clone)]
pub struct Settings {
    pub language: Language,
    pub theme: AppTheme,
    pub rows_per_page: usize,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
pub enum AppTheme {
    #[default]
    Dark,
    Light,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::Pt,
            theme: AppTheme::Dark,
            rows_per_page: 1000,
        }
    }
}

#[derive(Default, Clone, PartialEq)]
pub enum ActiveTab {
    #[default]
    Data,
    Schema,
    Stats,
    Sql,
}

#[derive(Default)]
pub struct StatsState {
    pub loading: bool,
    pub cancelled: bool,
    pub result: Option<Vec<(String, ColumnStats)>>,
    pub total_rows: i64,
    pub error: Option<DbError>,
}

use super::integrity::AsyncIntegrity;
use super::Notice;

pub type AsyncStatsResult = Arc<Mutex<Option<Result<(Vec<(String, ColumnStats)>, i64), DbError>>>>;
pub type AsyncTableData = Arc<Mutex<Option<Result<(Vec<String>, Vec<Vec<String>>), DbError>>>>;
pub type AsyncRowCount = Arc<Mutex<Option<Result<i64, DbError>>>>;

pub struct App {
    pub settings: Settings,
    pub(crate) settings_path: String,
    pub(crate) favorites_path: String,
    pub(crate) history_path: String,

    pub(crate) db: Option<DatabaseManager>,
    pub(crate) db_path: String,

    pub(crate) tables: Vec<String>,
    pub(crate) table_search: String,
    pub(crate) selected_table: Option<String>,

    // Data tab
    pub(crate) filter: FilterConfig,
    pub(crate) filter_col_options: Vec<String>,
    pub(crate) current_page: usize,
    pub(crate) total_pages: usize,
    pub(crate) total_rows: i64,
    pub(crate) rows_per_page_str: String,
    pub(crate) columns: Vec<String>,
    pub(crate) rows: Vec<Vec<String>>,
    pub(crate) sort_col: Option<String>,
    pub(crate) sort_asc: bool,
    pub(crate) loading_data: bool,

    // Schema tab
    pub(crate) schema_text: Option<String>,

    // Stats tab
    pub(crate) stats: StatsState,
    pub(crate) stats_result_chan: Option<AsyncStatsResult>,
    pub(crate) stats_export_data: Option<Vec<(String, ColumnStats)>>,
    pub(crate) stats_total_rows: i64,

    // SQL tab
    pub(crate) sql_input: String,
    pub(crate) sql_columns: Vec<String>,
    pub(crate) sql_rows: Vec<Vec<String>>,
    pub(crate) sql_error: Option<DbError>,
    pub(crate) sql_autocomplete: Vec<String>,
    pub(crate) history: VecDeque<String>,
    pub(crate) favorites: Vec<String>,

    pub(crate) active_tab: ActiveTab,

    // Dialogs
    pub(crate) create_table_dialog: Option<CreateTableDialog>,
    pub(crate) edit_dialog: Option<EditRecordDialog>,
    pub(crate) erd_window: Option<ErdWindow>,
    pub(crate) input_dialog: Option<InputDialog>,
    pub(crate) confirm_vacuum: bool,
    pub(crate) confirm_drop_table: Option<String>,
    pub(crate) confirm_delete_record: Option<(String, i64)>,

    // Context menus
    pub(crate) tree_ctx_row: Option<(i64, Vec<String>, egui::Pos2)>,
    pub(crate) sidebar_ctx_table: Option<(String, egui::Pos2)>,
    pub(crate) ctx_menu_just_opened: bool,

    // Status
    /// Waiting for the interface to show them.
    pub(crate) notices: Vec<Notice>,
    /// The message on screen and the seconds it has left; written by the interface.
    pub(crate) toast: Option<(String, f64)>,
    pub(crate) show_about: bool,
    pub(crate) about_icon: Option<egui::TextureHandle>,

    // Pending async data load
    pub(crate) pending_load: Option<AsyncTableData>,
    pub(crate) pending_page: usize,
    pub(crate) pending_total: Option<AsyncRowCount>,

    /// The integrity check in progress or its result, while its window is open.
    pub(crate) integrity: Option<AsyncIntegrity>,
}

/// A value being asked for; the interface words the question from the action.
pub struct InputDialog {
    pub value: String,
    pub action: InputAction,
}

#[derive(Clone)]
pub enum InputAction {
    RenameTable(String),
    ImportCsvName(String),
}
