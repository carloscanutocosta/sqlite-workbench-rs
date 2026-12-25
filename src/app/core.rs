use crate::db::FilterConfig;
use crate::i18n;

use super::{ActiveTab, App};

impl App {
    pub(crate) fn base_keywords() -> Vec<String> {
        super::SQL_KEYWORDS.iter().map(|s| s.to_string()).collect()
    }

    pub(crate) fn t(&self) -> &'static i18n::T {
        i18n::get(&self.settings.language)
    }

    pub(crate) fn save_settings(&self) {
        if let Ok(s) = serde_json::to_string_pretty(&self.settings) {
            let _ = std::fs::write(&self.settings_path, s);
        }
    }

    pub(crate) fn save_favorites(&self) {
        if let Ok(s) = serde_json::to_string_pretty(&self.favorites) {
            let _ = std::fs::write(&self.favorites_path, s);
        }
    }

    pub(crate) fn save_history(&self) {
        let v: Vec<&String> = self.history.iter().collect();
        if let Ok(s) = serde_json::to_string_pretty(&v) {
            let _ = std::fs::write(&self.history_path, s);
        }
    }

    pub(crate) fn toast_error(&mut self, detail: &dyn std::fmt::Display) {
        let detail = detail.to_string();
        self.toast(i18n::fill(
            self.t().error_with_detail,
            &[("detail", &detail)],
        ));
    }

    pub(crate) fn toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), 3.0));
    }

    pub(crate) fn refresh_tables(&mut self) {
        if let Some(db) = &self.db {
            self.tables = db.get_tables().unwrap_or_default();
            self.update_autocomplete();
        }
    }

    pub(crate) fn update_autocomplete(&mut self) {
        let mut list = Self::base_keywords();
        if let Some(db) = &self.db {
            for t in &self.tables {
                list.push(t.clone());
                if let Ok(cols) = db.get_columns(t) {
                    list.extend(cols);
                }
            }
        }
        list.sort_by_key(|a| a.to_lowercase());
        list.dedup();
        self.sql_autocomplete = list;
    }

    pub(crate) fn load_table(&mut self, name: &str) {
        let name = name.to_string();
        self.selected_table = Some(name.clone());
        self.current_page = 1;
        self.sort_col = None;
        self.sort_asc = true;
        self.filter = FilterConfig {
            column: String::new(),
            operator: "LIKE".into(),
            value: String::new(),
        };

        if let Some(db) = &self.db {
            self.schema_text = db.get_table_schema(&name);
            let cols = db.get_columns(&name).unwrap_or_default();
            self.filter_col_options = cols;
        }

        self.active_tab = ActiveTab::Data;
        self.start_data_load(1, true);
        self.start_stats_load();
    }

    pub(crate) fn push_history(&mut self, query: &str) {
        let q = query.to_string();
        if self.history.front().map(|h| h != &q).unwrap_or(true) {
            self.history.push_front(q);
            if self.history.len() > 20 {
                self.history.pop_back();
            }
            self.save_history();
        }
    }
}
