//! State of the application and what it does. Drawing is in `ui`.

mod actions;
mod async_ops;
mod confirmations;
mod core;
mod diagram;
mod forms;
mod integrity;
mod load;
mod notice;
mod state;
#[cfg(test)]
mod tests;

pub use confirmations::PendingAction;
pub use diagram::DiagramTable;
pub use forms::{ColumnRow, FkRow, NameAction, NameForm, RecordForm, TableForm};
pub use notice::Notice;

pub use state::{ActiveTab, App, AppTheme, Settings, StatsState, SQL_KEYWORDS};
use state::{AsyncStatsResult, AsyncTableData};
