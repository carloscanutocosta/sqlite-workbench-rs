//! The application driven without a window.

use std::path::{Path, PathBuf};

use super::{ActiveTab, App, InputAction, Notice};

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
    assert!(app.input_dialog.is_none());
    assert!(!dir.file("out.csv").exists());
}

#[test]
fn a_csv_is_imported_once_the_table_is_named() {
    let dir = Folder::new("import");
    let mut app = with_table(&dir);
    std::fs::write(dir.file("in.csv"), "n;v\n1;2\n3;4\n").unwrap();
    app.start_csv_import(&dir.file("in.csv"));
    let action = app.input_dialog.take().unwrap().action;
    assert!(matches!(action, InputAction::ImportCsvName(_)));
    app.execute_input_action(action, "imported".into());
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
