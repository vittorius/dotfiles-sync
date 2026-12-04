//! Open and migrate the local SQLite database.

use std::path::Path;

use rusqlite::{Connection, TransactionBehavior};

const MIGRATIONS: &[&str] = &[include_str!("../migrations/0001_initial.sql")];

/// Open the database and apply pending schema migrations.
pub fn open(path: &Path) -> rusqlite::Result<Connection> {
    let mut connection = Connection::open(path)?;
    apply_migrations(&mut connection, MIGRATIONS)?;
    Ok(connection)
}

fn apply_migrations(connection: &mut Connection, migrations: &[&str]) -> rusqlite::Result<()> {
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let version: usize = transaction.pragma_query_value(None, "user_version", |row| row.get(0))?;

    let pending = migrations
        .get(version..)
        .ok_or(rusqlite::Error::InvalidQuery)?;
    for (index, sql) in pending.iter().enumerate() {
        transaction.execute_batch(sql)?;
        transaction.pragma_update(None, "user_version", version + index + 1)?;
    }

    transaction.commit()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_migration_rolls_back_schema_and_version() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.sqlite");
        let mut connection = open(&path).unwrap();

        let migrations = [
            MIGRATIONS[0],
            "CREATE TABLE first_change (id INTEGER);",
            "CREATE TABLE partial_change (id INTEGER); INSERT INTO missing_table VALUES (1);",
        ];
        assert!(apply_migrations(&mut connection, &migrations).is_err());
        drop(connection);

        let reopened = Connection::open(&path).unwrap();
        let version: i64 = reopened
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, 1);

        let changes: i64 = reopened
            .query_row(
                "SELECT COUNT(*) FROM sqlite_schema WHERE name IN ('first_change', 'partial_change')",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(changes, 0);
    }
}
