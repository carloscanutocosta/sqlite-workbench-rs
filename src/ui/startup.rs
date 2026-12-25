//! Start of the application: preferences, theme and icon.

use std::collections::VecDeque;

use crate::app::{ActiveTab, App, AppTheme, Settings, StatsState};
use crate::db::FilterConfig;
use crate::i18n;

use super::style;

impl App {
    pub fn new(cc: &eframe::CreationContext) -> Self {
        let settings_path = "settings.json".to_string();
        let settings: Settings = std::fs::read_to_string(&settings_path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();

        let mut visuals = if settings.theme == AppTheme::Dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.override_text_color = None;
        cc.egui_ctx.set_visuals(visuals);
        style::apply(&cc.egui_ctx);
        cc.egui_ctx.set_fonts(egui::FontDefinitions::default());

        let about_icon = {
            let bytes = include_bytes!("../../Assets/Icons/icon.png");
            image::load_from_memory(bytes).ok().map(|img| {
                let rgba = img.into_rgba8();
                let (w, h) = rgba.dimensions();
                let color_image =
                    egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
                cc.egui_ctx
                    .load_texture("about_icon", color_image, egui::TextureOptions::LINEAR)
            })
        };

        let favorites_path = "favorites.json".to_string();
        let history_path = "history.json".to_string();

        let favorites: Vec<String> = std::fs::read_to_string(&favorites_path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();

        let history_vec: Vec<String> = std::fs::read_to_string(&history_path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();

        let rows_per_page_str = settings.rows_per_page.to_string();

        let sql_input = format!(
            "-- {}\nSELECT * FROM sqlite_master;",
            i18n::get(&settings.language).sql_hint
        );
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
            sql_input,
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
            toast: None,
            show_about: false,
            about_icon,
            pending_load: None,
            pending_page: 1,
            pending_total: None,
        }
    }
}
