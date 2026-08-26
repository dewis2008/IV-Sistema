use crate::domain::contracts::{Client, SaveClientRequest};
use crate::error::AppError;
use rusqlite::{params, Connection};
use uuid::Uuid;

pub fn list_clients(
    conn: &Connection,
    include_archived: bool,
) -> Result<Vec<Client>, AppError> {
    let sql = if include_archived {
        "SELECT id, client_type, name, code, vat_code, address, email, phone, notes, is_archived, created_at, updated_at
         FROM clients
         ORDER BY name ASC"
    } else {
        "SELECT id, client_type, name, code, vat_code, address, email, phone, notes, is_archived, created_at, updated_at
         FROM clients
         WHERE is_archived = 0
         ORDER BY name ASC"
    };

    let mut stmt = conn.prepare(sql)?;
    let clients = stmt
        .query_map([], |row| {
            Ok(Client {
                id: row.get(0)?,
                client_type: row.get(1)?,
                name: row.get(2)?,
                code: row.get(3)?,
                vat_code: row.get(4)?,
                address: row.get(5)?,
                email: row.get(6)?,
                phone: row.get(7)?,
                notes: row.get(8)?,
                is_archived: row.get::<_, i64>(9)? != 0,
                created_at: row.get(10)?,
                updated_at: row.get(11)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(clients)
}

pub fn get_client_by_id(conn: &Connection, id: &str) -> Result<Client, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, client_type, name, code, vat_code, address, email, phone, notes, is_archived, created_at, updated_at
         FROM clients
         WHERE id = ?1",
    )?;

    let client = stmt
        .query_row(params![id], |row| {
            Ok(Client {
                id: row.get(0)?,
                client_type: row.get(1)?,
                name: row.get(2)?,
                code: row.get(3)?,
                vat_code: row.get(4)?,
                address: row.get(5)?,
                email: row.get(6)?,
                phone: row.get(7)?,
                notes: row.get(8)?,
                is_archived: row.get::<_, i64>(9)? != 0,
                created_at: row.get(10)?,
                updated_at: row.get(11)?,
            })
        })
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => {
                AppError::NotFound(format!("Klientas su ID {} nerastas", id))
            }
            other => AppError::Database(other),
        })?;

    Ok(client)
}

pub fn save_client(conn: &Connection, req: &SaveClientRequest) -> Result<Client, AppError> {
    let id = req.id.clone().unwrap_or_else(|| Uuid::new_v4().to_string());
    let is_archived_int = if req.is_archived { 1 } else { 0 };

    conn.execute(
        "INSERT INTO clients (
            id, client_type, name, code, vat_code, address, email, phone, notes, is_archived, updated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
         ON CONFLICT(id) DO UPDATE SET
            client_type = excluded.client_type,
            name = excluded.name,
            code = excluded.code,
            vat_code = excluded.vat_code,
            address = excluded.address,
            email = excluded.email,
            phone = excluded.phone,
            notes = excluded.notes,
            is_archived = excluded.is_archived,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
        params![
            id,
            req.client_type,
            req.name,
            req.code,
            req.vat_code,
            req.address,
            req.email,
            req.phone,
            req.notes,
            is_archived_int
        ],
    )?;

    get_client_by_id(conn, &id)
}

pub fn set_client_archived(conn: &Connection, id: &str, archived: bool) -> Result<(), AppError> {
    let is_archived_int = if archived { 1 } else { 0 };
    let rows = conn.execute(
        "UPDATE clients SET is_archived = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE id = ?2",
        params![is_archived_int, id],
    )?;
    if rows == 0 {
        return Err(AppError::NotFound(format!("Klientas su ID {} nerastas", id)));
    }
    Ok(())
}
