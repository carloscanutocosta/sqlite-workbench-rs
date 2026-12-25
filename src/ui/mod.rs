//! Everything that draws with `egui`.

mod about;
mod confirm;
mod context_menus;
mod create_table;
mod dialogs;
mod edit_record;
mod erd;
mod error_text;
mod file_dialogs;
mod frame;
mod integrity;
mod notices;
mod sidebar;
mod startup;
mod style;
mod tab_data;
mod tab_sql;
mod tab_stats;
mod tabs;

use crate::app::App;
use erd::ErdWindow;

/// The `egui` interface: the application it shows and what only the screen needs.
pub struct Gui {
    app: App,
    /// The diagram on screen, with where each table was dragged to.
    erd_window: Option<ErdWindow>,
    // Context menus: what they are about and where they were opened.
    tree_ctx_row: Option<(i64, Vec<String>, egui::Pos2)>,
    sidebar_ctx_table: Option<(String, egui::Pos2)>,
    ctx_menu_just_opened: bool,
    /// The message in the footer and the seconds it has left.
    toast: Option<(String, f64)>,
    show_about: bool,
    about_icon: Option<egui::TextureHandle>,
}
