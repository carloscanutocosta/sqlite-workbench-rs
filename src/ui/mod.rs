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

pub use create_table::CreateTableDialog;
pub use edit_record::EditRecordDialog;
pub use erd::ErdWindow;
