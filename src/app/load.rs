//! The application as it starts: saved preferences and nothing open.

use std::collections::VecDeque;
use std::path::Path;

use crate::db::FilterConfig;

use super::{ActiveTab, App, Settings, StatsState};

impl App {
    /// Reads the preferences, favourites and history kept in `dir`.
    pub fn load(dir: &Path) -> Self {
        let file = |name: &str| dir.join(name).to_string_lossy().to_string();
        let settings_path = file("settings.json");
        let settings: Settings = std::fs::read_to_string(&settings_path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();

        let favorites_path = file("favorites.json");
        let history_path = file("history.json");

        let favorites: Vec<String> = std::fs::read_to_string(&favorites_path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();

        let history_vec: Vec<String> = std::fs::read_to_string(&history_path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();

        let rows_per_page_str = settings.rows_per_page.to_string();

        Self {
            settings,
            settings_path,
            favorites_path,
            history_path,
            db: None,
            db_path: String::new(),
            tables: vec![],
            table_search: String::new(),
            selected_table: None,
            filter: FilterConfig {
                column: String::new(),
                operator: "LIKE".into(),
                value: String::new(),
            },
            filter_col_options: vec![],
            current_page: 1,
            total_pages: 1,
            total_rows: 0,
            rows_per_page_str,
            columns: vec![],
            rows: vec![],
            sort_col: None,
            sort_asc: true,
            loading_data: false,
            schema_text: None,
            stats: StatsState::default(),
            stats_result_chan: None,
            stats_export_data: None,
            stats_total_rows: 0,
            sql_input: String::new(),
            sql_columns: vec![],
            sql_rows: vec![],
            sql_error: None,
            sql_autocomplete: Self::base_keywords(),
            history: VecDeque::from(history_vec),
            favorites,
            active_tab: ActiveTab::default(),
            create_table_dialog: None,
            edit_dialog: None,
            erd_window: None,
            integrity: None,
            input_dialog: None,
            confirm_vacuum: false,
            confirm_drop_table: None,
            confirm_delete_record: None,
            tree_ctx_row: None,
            sidebar_ctx_table: None,
            ctx_menu_just_opened: false,
            notices: vec![],
            toast: None,
            show_about: false,
            about_icon: None,
            pending_load: None,
            pending_page: 1,
            pending_total: None,
        }
    }
}
