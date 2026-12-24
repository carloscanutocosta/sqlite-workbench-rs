use super::*;

fn column(name: &str, col_type: &str) -> ColumnDef {
    ColumnDef {
        name: name.into(),
        col_type: col_type.into(),
        pk: false,
        ai: false,
        nn: false,
    }
}

fn database(columns: &[ColumnDef]) -> DatabaseManager {
    let db = DatabaseManager::open(":memory:").unwrap();
    db.create_table("t", columns, &[]).unwrap();
    db
}

fn pairs(column: &str, value: &str) -> Vec<(String, String)> {
    vec![(column.into(), value.into())]
}

#[test]
fn opening_a_directory_reports_open_failure() {
    let result = DatabaseManager::open(env!("CARGO_MANIFEST_DIR")).map(|_| ());
    assert!(matches!(result, Err(DbError::Open(_))), "{result:?}");
}

#[test]
fn creating_a_table_without_name_or_columns_is_rejected() {
    let db = DatabaseManager::open(":memory:").unwrap();
    let columns = [column("a", "TEXT")];
    assert_eq!(
        db.create_table("  ", &columns, &[]),
        Err(DbError::EmptyTableName)
    );
    assert_eq!(db.create_table("t", &[], &[]), Err(DbError::NoColumns));
}

#[test]
fn saving_without_data_is_rejected() {
    let db = database(&[column("a", "TEXT")]);
    assert_eq!(db.insert_record("t", &[]), Err(DbError::NoData));
    assert_eq!(db.update_record("t", 1, &[]), Err(DbError::NoData));
}

#[test]
fn changing_a_missing_row_is_reported() {
    let db = database(&[column("a", "TEXT")]);
    assert_eq!(
        db.update_record("t", 99, &pairs("a", "x")),
        Err(DbError::NotUpdated)
    );
    assert_eq!(db.delete_record("t", 99), Err(DbError::NotDeleted));
}

#[test]
fn wrong_types_carry_column_type_and_value() {
    let db = database(&[column("age", "INTEGER"), column("price", "REAL")]);
    assert_eq!(
        db.insert_record("t", &pairs("age", "ten")),
        Err(DbError::NotInteger {
            column: "age".into(),
            col_type: "INTEGER".into(),
            value: "ten".into(),
        })
    );
    assert_eq!(
        db.insert_record("t", &pairs("price", "cheap")),
        Err(DbError::NotNumber {
            column: "price".into(),
            col_type: "REAL".into(),
            value: "cheap".into(),
        })
    );
}

#[test]
fn importing_an_empty_csv_reports_missing_headers() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".artifacts");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("empty.csv");
    std::fs::write(&path, "").unwrap();
    let db = DatabaseManager::open(":memory:").unwrap();
    assert_eq!(
        db.import_csv(path.to_str().unwrap(), "t"),
        Err(DbError::CsvNoHeaders)
    );
}

#[test]
fn schema_of_a_missing_table_is_absent() {
    let db = database(&[column("a", "TEXT")]);
    assert!(db.get_table_schema("t").is_some());
    assert_eq!(db.get_table_schema("missing"), None);
}

#[test]
fn columns_named_all_or_todos_filter_only_themselves() {
    for name in ["All", "Todos"] {
        let db = database(&[column(name, "TEXT"), column("other", "TEXT")]);
        db.insert_record("t", &pairs("other", "needle")).unwrap();
        let filter = FilterConfig {
            column: name.into(),
            operator: "LIKE".into(),
            value: "needle".into(),
        };
        assert_eq!(db.get_row_count("t", &filter), Ok(0), "column {name}");
    }
}

#[test]
fn an_empty_filter_column_searches_every_column() {
    let db = database(&[column("a", "TEXT"), column("b", "TEXT")]);
    db.insert_record("t", &pairs("b", "needle")).unwrap();
    let filter = FilterConfig {
        column: String::new(),
        operator: "LIKE".into(),
        value: "needle".into(),
    };
    assert_eq!(db.get_row_count("t", &filter), Ok(1));
}
