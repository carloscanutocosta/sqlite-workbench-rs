//! State of the application and what it does. Drawing is in `ui`.

mod actions;
mod async_ops;
mod core;
mod integrity;
mod state;
mod table_actions;

pub use state::{
    ActiveTab, App, AppTheme, InputAction, InputDialog, Settings, StatsState, SQL_KEYWORDS,
};
use state::{AsyncStatsResult, AsyncTableData};
