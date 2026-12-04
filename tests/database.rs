use dotfiles_sync::database;

#[test]
fn opening_database_applies_initial_migration_and_can_be_repeated() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");

    for _ in 0..2 {
        let connection = database::open(&path).expect("open temporary database");
        let version: i64 = connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("read schema version");
        assert_eq!(version, 1);
    }
}
