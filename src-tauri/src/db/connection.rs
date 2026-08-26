use crate::error::AppError;
use rusqlite::Connection;
use std::path::Path;

pub fn open_connection(path: &Path) -> Result<Connection, AppError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let conn = Connection::open(path)?;
    configure_connection(&conn)?;
    Ok(conn)
}

pub fn open_in_memory() -> Result<Connection, AppError> {
    let conn = Connection::open_in_memory()?;
    configure_connection(&conn)?;
    Ok(conn)
}

pub fn configure_connection(conn: &Connection) -> Result<(), AppError> {
    conn.execute_batch(
        "
        PRAGMA foreign_keys = ON;
        PRAGMA journal_mode = WAL;
        PRAGMA synchronous = NORMAL;
        PRAGMA busy_timeout = 5000;
        PRAGMA trusted_schema = OFF;
        ",
    )?;
    Ok(())
}

pub fn run_integrity_check(conn: &Connection) -> Result<bool, AppError> {
    let mut stmt = conn.prepare("PRAGMA quick_check")?;
    let result: String = stmt.query_row([], |row| row.get(0))?;
    Ok(result == "ok")
}
