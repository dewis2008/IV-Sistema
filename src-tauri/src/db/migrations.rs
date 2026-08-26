use crate::error::AppError;
use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};

pub struct Migration {
    pub version: i64,
    pub name: &'static str,
    pub sql: &'static str,
}

pub const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        name: "0001_initial",
        sql: include_str!("../../migrations/0001_initial.sql"),
    },
    Migration {
        version: 2,
        name: "0002_profiles",
        sql: include_str!("../../migrations/0002_profiles.sql"),
    },
    Migration {
        version: 3,
        name: "0003_invoices",
        sql: include_str!("../../migrations/0003_invoices.sql"),
    },
    Migration {
        version: 4,
        name: "0004_payments_credit",
        sql: include_str!("../../migrations/0004_payments_credit.sql"),
    },
];

fn compute_checksum(sql: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(sql.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn run_migrations(conn: &mut Connection) -> Result<(), AppError> {
    // Užtikriname, kad schema_migrations lentelė egzistuoja
    conn.execute(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            checksum TEXT NOT NULL,
            applied_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
        )",
        [],
    )?;

    for migration in MIGRATIONS {
        let checksum = compute_checksum(migration.sql);

        let existing: Option<(String,)> = conn
            .query_row(
                "SELECT checksum FROM schema_migrations WHERE version = ?1",
                params![migration.version],
                |row| Ok((row.get(0)?,)),
            )
            .ok();

        if let Some((stored_checksum,)) = existing {
            if stored_checksum != checksum {
                return Err(AppError::Conflict(format!(
                    "Migracijos {} kontrolinė suma nesutampa su pritaikyta versija!",
                    migration.name
                )));
            }
            continue;
        }

        // Vykdome migraciją atominėje transakcijoje
        let tx = conn.transaction()?;
        tx.execute_batch(migration.sql)?;
        tx.execute(
            "INSERT INTO schema_migrations (version, name, checksum) VALUES (?1, ?2, ?3)",
            params![migration.version, migration.name, checksum],
        )?;
        tx.commit()?;
    }

    Ok(())
}

pub fn get_current_schema_version(conn: &Connection) -> Result<i64, AppError> {
    let version: Option<i64> = conn
        .query_row(
            "SELECT MAX(version) FROM schema_migrations",
            [],
            |row| row.get(0),
        )
        .ok()
        .flatten();

    Ok(version.unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::connection::open_in_memory;

    #[test]
    fn test_migrations_run_successfully() {
        let mut conn = open_in_memory().unwrap();
        run_migrations(&mut conn).unwrap();

        let ver = get_current_schema_version(&conn).unwrap();
        assert_eq!(ver, 4);

        // Pakartotinis paleidimas yra idempotentinis
        assert!(run_migrations(&mut conn).is_ok());
    }
}
