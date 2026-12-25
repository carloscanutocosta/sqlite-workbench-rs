//! What the entity-relationship diagram shows; where each table is drawn is up to
//! the interface.

use crate::db::ForeignKey;

use super::App;

pub struct DiagramTable {
    pub name: String,
    pub columns: Vec<String>,
    pub foreign_keys: Vec<ForeignKey>,
}

impl App {
    /// The tables of the open database, `None` when there is none.
    pub(crate) fn diagram(&self) -> Option<Vec<DiagramTable>> {
        let db = self.db.as_ref()?;
        Some(
            self.tables
                .iter()
                .map(|name| DiagramTable {
                    name: name.clone(),
                    columns: db.get_columns(name).unwrap_or_default(),
                    foreign_keys: db.get_foreign_keys(name).unwrap_or_default(),
                })
                .collect(),
        )
    }
}
