//! What is being asked for in the forms, and what submitting them does. The
//! interface draws them and writes what is typed into these fields.

use crate::db::{ColumnDef, ForeignKeyDef};

use super::{App, Notice};

/// A column of the table being created.
pub struct ColumnRow {
    pub name: String,
    pub col_type: String,
    pub pk: bool,
    pub ai: bool,
    pub nn: bool,
}

impl Default for ColumnRow {
    fn default() -> Self {
        Self {
            name: String::new(),
            col_type: "TEXT".into(),
            pk: false,
            ai: false,
            nn: false,
        }
    }
}

/// A foreign key of the table being created.
pub struct FkRow {
    pub from_col: String,
    pub ref_table: String,
    pub ref_col: String,
}

impl Default for FkRow {
    fn default() -> Self {
        Self {
            from_col: String::new(),
            ref_table: String::new(),
            ref_col: "id".into(),
        }
    }
}

pub struct TableForm {
    pub table_name: String,
    pub columns: Vec<ColumnRow>,
    pub fks: Vec<FkRow>,
}

impl TableForm {
    /// Starts with the usual `id` primary key.
    fn new() -> Self {
        Self {
            table_name: String::new(),
            columns: vec![ColumnRow {
                name: "id".into(),
                col_type: "INTEGER".into(),
                pk: true,
                ai: true,
                nn: false,
            }],
            fks: vec![],
        }
    }
}

/// A record being inserted (no `rowid`) or edited.
pub struct RecordForm {
    /// Where it is saved: the table selected when the form was opened.
    pub table: String,
    pub rowid: Option<i64>,
    pub columns: Vec<String>,
    pub values: Vec<String>,
}

/// A single name being asked for; the interface words the question from the action.
pub struct NameForm {
    pub value: String,
    pub action: NameAction,
}

#[derive(Clone)]
pub enum NameAction {
    RenameTable(String),
    ImportCsv(String),
}

impl App {
    /// Forms and pending actions belong to the database they were opened on.
    pub(super) fn discard_forms(&mut self) {
        self.table_form = None;
        self.record_form = None;
        self.name_form = None;
        self.pending = None;
    }

    pub(crate) fn open_table_form(&mut self) {
        self.table_form = Some(TableForm::new());
    }

    /// Creates the table. Without a name, or if it fails, the form stays open.
    pub(crate) fn submit_table_form(&mut self) {
        let (Some(db), Some(form)) = (&self.db, &self.table_form) else {
            return;
        };
        let name = form.table_name.trim().to_string();
        if name.is_empty() {
            return;
        }
        let columns: Vec<ColumnDef> = form
            .columns
            .iter()
            .map(|r| ColumnDef {
                name: r.name.clone(),
                col_type: r.col_type.clone(),
                pk: r.pk,
                ai: r.ai,
                nn: r.nn,
            })
            .collect();
        let fks: Vec<ForeignKeyDef> = form
            .fks
            .iter()
            .filter(|f| !f.from_col.is_empty() && !f.ref_table.is_empty())
            .map(|f| ForeignKeyDef {
                from_col: f.from_col.clone(),
                ref_table: f.ref_table.clone(),
                ref_col: f.ref_col.clone(),
            })
            .collect();
        match db.create_table(&name, &columns, &fks) {
            Ok(()) => {
                self.table_form = None;
                self.refresh_tables();
                self.load_table(&name);
                self.notify(Notice::Success);
            }
            Err(e) => self.notify(Notice::Database(e)),
        }
    }

    /// The first column shown is the `rowid`, which is not edited.
    fn record_columns(&self) -> Vec<String> {
        self.columns.iter().skip(1).cloned().collect()
    }

    pub(crate) fn open_insert_form(&mut self) {
        let Some(table) = self.selected_table.clone() else {
            return;
        };
        let columns = self.record_columns();
        self.record_form = Some(RecordForm {
            table,
            rowid: None,
            values: vec![String::new(); columns.len()],
            columns,
        });
    }

    /// `row` is the row as shown, starting with its `rowid`.
    pub(crate) fn open_edit_form(&mut self, rowid: i64, row: Vec<String>) {
        let Some(table) = self.selected_table.clone() else {
            return;
        };
        self.record_form = Some(RecordForm {
            table,
            rowid: Some(rowid),
            columns: self.record_columns(),
            values: row.into_iter().skip(1).collect(),
        });
    }

    /// Saves the record in the form's table. If it fails, the form stays open.
    pub(crate) fn submit_record_form(&mut self) {
        let (Some(db), Some(form)) = (&self.db, &self.record_form) else {
            return;
        };
        let pairs: Vec<(String, String)> = form
            .columns
            .iter()
            .cloned()
            .zip(form.values.iter().cloned())
            .collect();
        let rowid = form.rowid;
        let result = match rowid {
            Some(rowid) => db.update_record(&form.table, rowid, &pairs),
            None => db.insert_record(&form.table, &pairs),
        };
        match result {
            Ok(()) => {
                self.record_form = None;
                self.notify(if rowid.is_some() {
                    Notice::RecordUpdated
                } else {
                    Notice::RecordInserted
                });
                self.start_data_load(self.current_page, rowid.is_none());
            }
            Err(e) => self.notify(Notice::Database(e)),
        }
    }

    pub(crate) fn open_rename_form(&mut self, table: &str) {
        self.name_form = Some(NameForm {
            value: table.to_string(),
            action: NameAction::RenameTable(table.to_string()),
        });
    }

    /// Renames or imports under the typed name; an empty name just closes the form.
    pub(crate) fn submit_name_form(&mut self) {
        let Some(NameForm { value, action }) = self.name_form.take() else {
            return;
        };
        let name = value.trim().to_string();
        if name.is_empty() {
            return;
        }
        let Some(db) = &self.db else {
            return;
        };
        match action {
            NameAction::RenameTable(old) => match db.rename_table(&old, &name) {
                Ok(()) => {
                    if self.selected_table.as_deref() == Some(old.as_str()) {
                        self.selected_table = Some(name);
                    }
                    self.refresh_tables();
                    self.notify(Notice::Success);
                }
                Err(e) => self.notify(Notice::Database(e)),
            },
            NameAction::ImportCsv(path) => match db.import_csv(&path, &name) {
                Ok(rows) => {
                    self.refresh_tables();
                    self.load_table(&name);
                    self.notify(Notice::Imported(rows));
                }
                Err(e) => self.notify(Notice::Database(e)),
            },
        }
    }
}
