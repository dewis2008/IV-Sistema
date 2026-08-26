use crate::domain::contracts::{DocumentSeries, SaveSeriesRequest};
use crate::error::AppError;
use rusqlite::{params, Connection};
use uuid::Uuid;

pub fn list_series(
    conn: &Connection,
    seller_id: &str,
) -> Result<Vec<DocumentSeries>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, seller_profile_id, doc_type, series, next_number, digit_count, is_active, created_at
         FROM document_series
         WHERE seller_profile_id = ?1
         ORDER BY series ASC",
    )?;

    let list = stmt
        .query_map(params![seller_id], |row| {
            Ok(DocumentSeries {
                id: row.get(0)?,
                seller_profile_id: row.get(1)?,
                doc_type: row.get(2)?,
                series: row.get(3)?,
                next_number: row.get(4)?,
                digit_count: row.get(5)?,
                is_active: row.get::<_, i64>(6)? != 0,
                created_at: row.get(7)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(list)
}

pub fn get_series_by_id(conn: &Connection, id: &str) -> Result<DocumentSeries, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, seller_profile_id, doc_type, series, next_number, digit_count, is_active, created_at
         FROM document_series
         WHERE id = ?1",
    )?;

    let s = stmt
        .query_row(params![id], |row| {
            Ok(DocumentSeries {
                id: row.get(0)?,
                seller_profile_id: row.get(1)?,
                doc_type: row.get(2)?,
                series: row.get(3)?,
                next_number: row.get(4)?,
                digit_count: row.get(5)?,
                is_active: row.get::<_, i64>(6)? != 0,
                created_at: row.get(7)?,
            })
        })
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => {
                AppError::NotFound(format!("Dokumentų serija su ID {} nerasta", id))
            }
            other => AppError::Database(other),
        })?;

    Ok(s)
}

pub fn save_series(
    conn: &Connection,
    req: &SaveSeriesRequest,
) -> Result<DocumentSeries, AppError> {
    let id = req.id.clone().unwrap_or_else(|| Uuid::new_v4().to_string());
    let is_active_int = if req.is_active { 1 } else { 0 };

    conn.execute(
        "INSERT INTO document_series (
            id, seller_profile_id, doc_type, series, next_number, digit_count, is_active
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(id) DO UPDATE SET
            doc_type = excluded.doc_type,
            series = excluded.series,
            next_number = excluded.next_number,
            digit_count = excluded.digit_count,
            is_active = excluded.is_active",
        params![
            id,
            req.seller_profile_id,
            req.doc_type,
            req.series.to_uppercase(),
            req.next_number,
            req.digit_count,
            is_active_int
        ],
    )?;

    get_series_by_id(conn, &id)
}
