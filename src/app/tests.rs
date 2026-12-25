//! The application driven without a window.

use std::path::{Path, PathBuf};

use super::{ActiveTab, App, ColumnRow, NameAction, Notice, PendingAction};

/// A folder of its own for each test, removed at the end.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("swb-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn notices(app: &mut App) -> Vec<Notice> {
    std::mem::take(&mut app.notices)
}

/// An application with a new database holding the table `t`.
fn with_table(dir: &Folder) -> App {
    let mut app = App::load(&dir.0);
    app.create_database(&dir.file("a.db"));
    app.sql_input = "CREATE TABLE t (a TEXT)".into();
    app.run_query();
    app.sql_input = "INSERT INTO t VALUES ('x')".into();
    app.run_query();
    notices(&mut app);
    app
}

#[test]
fn a_new_database_is_created_and_announced() {
    let dir = Folder::new("new");
    let mut app = App::load(&dir.0);
    app.create_database(&dir.file("a.db"));
    assert_eq!(notices(&mut app), [Notice::Success]);
    assert!(dir.file("a.db").exists());
}

#[test]
fn opening_a_database_without_tables_warns() {
    let dir = Folder::new("empty");
    let mut app = App::load(&dir.0);
    app.create_database(&dir.file("a.db"));
    notices(&mut app);
    app.open_database(&dir.file("a.db"));
    assert_eq!(notices(&mut app), [Notice::DatabaseEmpty]);
}

#[test]
fn import_and_export_without_a_database_or_data_are_refused() {
    let dir = Folder::new("refused");
    let mut app = App::load(&dir.0);
    app.start_csv_import(Path::new("a.csv"));
    app.export_data(&dir.file("out.csv"));
    assert_eq!(
        notices(&mut app),
        [Notice::LoadDatabaseFirst, Notice::NoDataToExport]
    );
    assert!(app.name_form.is_none());
    assert!(!dir.file("out.csv").exists());
}

#[test]
fn a_csv_is_imported_once_the_table_is_named() {
    let dir = Folder::new("import");
    let mut app = with_table(&dir);
    std::fs::write(dir.file("in.csv"), "n;v\n1;2\n3;4\n").unwrap();
    app.start_csv_import(&dir.file("in.csv"));
    let form = app.name_form.as_mut().unwrap();
    assert!(matches!(form.action, NameAction::ImportCsv(_)));
    form.value = "imported".into();
    app.submit_name_form();
    assert_eq!(notices(&mut app), [Notice::Imported(2)]);
    assert!(app.tables.contains(&"imported".to_string()));
}

#[test]
fn query_results_are_exported_as_csv_and_json() {
    let dir = Folder::new("export");
    let mut app = with_table(&dir);
    app.active_tab = ActiveTab::Sql;
    app.sql_input = "SELECT a FROM t".into();
    app.run_query();
    app.export_data(&dir.file("out.csv"));
    app.export_data(&dir.file("out.json"));
    assert_eq!(notices(&mut app), [Notice::Exported, Notice::Exported]);
    let csv = std::fs::read_to_string(dir.file("out.csv")).unwrap();
    assert_eq!(csv, "a\nx\n");
    let json = std::fs::read_to_string(dir.file("out.json")).unwrap();
    assert!(json.contains("\"a\": \"x\""), "{json}");
}

#[test]
fn an_export_that_cannot_be_written_is_reported() {
    let dir = Folder::new("unwritable");
    let mut app = with_table(&dir);
    app.active_tab = ActiveTab::Sql;
    app.sql_input = "SELECT a FROM t".into();
    app.run_query();
    app.export_data(&dir.file("missing").join("out.csv"));
    assert!(matches!(notices(&mut app)[..], [Notice::ExportFailed(_)]));
}

/// The rows of `t`, read directly from the database.
fn rows(app: &App) -> Vec<Vec<String>> {
    let db = app.db.as_ref().unwrap();
    db.execute_query("SELECT a FROM t ORDER BY rowid")
        .unwrap()
        .1
}

#[test]
fn a_table_is_dropped_only_when_confirmed() {
    let dir = Folder::new("drop");
    let mut app = with_table(&dir);

    app.ask(PendingAction::DropTable("t".into()));
    app.cancel();
    app.confirm();
    assert_eq!(app.tables, ["t"]);
    assert!(notices(&mut app).is_empty());

    app.ask(PendingAction::DropTable("t".into()));
    assert_eq!(app.tables, ["t"], "asking does not drop");
    app.confirm();
    assert!(app.tables.is_empty());
    assert!(app.pending_action().is_none());
    assert_eq!(notices(&mut app), [Notice::Success]);
}

#[test]
fn a_record_is_deleted_only_when_confirmed() {
    let dir = Folder::new("delete");
    let mut app = with_table(&dir);
    let delete = PendingAction::DeleteRecord {
        table: "t".into(),
        rowid: 1,
    };

    app.ask(delete.clone());
    app.cancel();
    app.confirm();
    assert_eq!(rows(&app).len(), 1);

    app.ask(delete);
    app.confirm();
    assert!(rows(&app).is_empty());
    assert_eq!(notices(&mut app), [Notice::Success]);
}

#[test]
fn compacting_waits_for_confirmation_and_needs_a_database() {
    let dir = Folder::new("compact");
    let mut app = App::load(&dir.0);
    app.ask(PendingAction::Compact);
    assert!(app.pending_action().is_none());

    let mut app = with_table(&dir);
    app.ask(PendingAction::Compact);
    assert!(notices(&mut app).is_empty());
    app.confirm();
    assert_eq!(notices(&mut app), [Notice::Vacuumed]);
}

#[test]
fn the_table_form_needs_a_name_and_stays_open_on_failure() {
    let dir = Folder::new("table-form");
    let mut app = with_table(&dir);

    app.open_table_form();
    app.submit_table_form();
    assert!(app.table_form.is_some());
    assert!(notices(&mut app).is_empty());

    app.table_form.as_mut().unwrap().table_name = "t".into();
    app.submit_table_form();
    assert!(app.table_form.is_some());
    assert!(matches!(notices(&mut app)[..], [Notice::Database(_)]));

    let form = app.table_form.as_mut().unwrap();
    form.table_name = "new".into();
    form.columns.push(ColumnRow {
        name: "b".into(),
        ..Default::default()
    });
    app.submit_table_form();
    assert!(app.table_form.is_none());
    assert!(app.tables.contains(&"new".to_string()));
    assert_eq!(notices(&mut app), [Notice::Success]);
}

#[test]
fn the_record_form_inserts_and_updates() {
    let dir = Folder::new("record-form");
    let mut app = with_table(&dir);
    app.selected_table = Some("t".into());
    app.columns = vec!["rowid".into(), "a".into()];

    app.open_insert_form();
    app.record_form.as_mut().unwrap().values[0] = "y".into();
    app.submit_record_form();
    assert_eq!(notices(&mut app), [Notice::RecordInserted]);

    app.open_edit_form(1, vec!["1".into(), "x".into()]);
    app.record_form.as_mut().unwrap().values[0] = "z".into();
    app.submit_record_form();
    assert_eq!(notices(&mut app), [Notice::RecordUpdated]);
    assert!(app.record_form.is_none());
    assert_eq!(rows(&app), [["z"], ["y"]]);
}

#[test]
fn a_table_is_renamed_from_the_name_form() {
    let dir = Folder::new("rename");
    let mut app = with_table(&dir);
    app.open_rename_form("t");
    app.name_form.as_mut().unwrap().value = " u ".into();
    app.submit_name_form();
    assert_eq!(app.tables, ["u"]);
    assert_eq!(notices(&mut app), [Notice::Success]);
}

#[test]
fn the_diagram_lists_the_tables_of_the_open_database() {
    let dir = Folder::new("diagram");
    assert!(App::load(&dir.0).diagram().is_none());
    let tables = with_table(&dir).diagram().unwrap();
    assert_eq!(tables.len(), 1);
    assert_eq!(tables[0].name, "t");
    assert_eq!(tables[0].columns, ["a"]);
}

#[test]
fn an_edit_goes_to_the_table_it_was_opened_on() {
    let dir = Folder::new("edit-target");
    let mut app = with_table(&dir);
    app.sql_input = "CREATE TABLE u (a TEXT)".into();
    app.run_query();
    app.sql_input = "INSERT INTO u VALUES ('untouched')".into();
    app.run_query();
    app.selected_table = Some("t".into());
    app.columns = vec!["rowid".into(), "a".into()];

    app.open_edit_form(1, vec!["1".into(), "x".into()]);
    app.record_form.as_mut().unwrap().values[0] = "changed".into();
    app.selected_table = Some("u".into());
    app.submit_record_form();

    assert_eq!(rows(&app), [["changed"]]);
    let db = app.db.as_ref().unwrap();
    let other = db.execute_query("SELECT a FROM u").unwrap().1;
    assert_eq!(other, [["untouched"]]);
}

#[test]
fn opening_another_database_discards_what_was_being_asked() {
    let dir = Folder::new("discard");
    let mut app = with_table(&dir);
    app.selected_table = Some("t".into());
    app.columns = vec!["rowid".into(), "a".into()];
    app.open_edit_form(1, vec!["1".into(), "x".into()]);
    app.open_table_form();
    app.open_rename_form("t");
    app.ask(PendingAction::DropTable("t".into()));

    app.open_database(&dir.file("a.db"));

    assert!(app.record_form.is_none());
    assert!(app.table_form.is_none());
    assert!(app.name_form.is_none());
    assert!(app.pending_action().is_none());
}
