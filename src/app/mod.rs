//! State of the application and what it does. Drawing is in `ui`.

mod actions;
mod async_ops;
mod core;
mod integrity;
mod load;
mod notice;
mod state;
mod table_actions;
#[cfg(test)]
mod tests;

pub use notice::Notice;

pub use state::{
    ActiveTab, App, AppTheme, InputAction, InputDialog, Settings, StatsState, SQL_KEYWORDS,
};
use state::{AsyncStatsResult, AsyncTableData};
