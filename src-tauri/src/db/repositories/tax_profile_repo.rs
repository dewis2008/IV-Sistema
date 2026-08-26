use crate::domain::contracts::{SaveTaxProfileRequest, TaxProfile};
use crate::error::AppError;
use rusqlite::{params, Connection};
use uuid::Uuid;

pub fn list_tax_profiles(
    conn: &Connection,
    seller_id: &str,
) -> Result<Vec<TaxProfile>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, seller_profile_id, name, rate_basis_points, scheme_code,
                legal_reference, is_default, is_active, version, created_at
         FROM tax_profiles
         WHERE seller_profile_id = ?1
         ORDER BY is_default DESC, name ASC",
    )?;

    let profiles = stmt
        .query_map(params![seller_id], |row| {
            Ok(TaxProfile {
                id: row.get(0)?,
                seller_profile_id: row.get(1)?,
                name: row.get(2)?,
                rate_basis_points: row.get(3)?,
                scheme_code: row.get(4)?,
                legal_reference: row.get(5)?,
                is_default: row.get::<_, i64>(6)? != 0,
                is_active: row.get::<_, i64>(7)? != 0,
                version: row.get(8)?,
                created_at: row.get(9)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(profiles)
}

pub fn save_tax_profile(
    conn: &mut Connection,
    req: &SaveTaxProfileRequest,
) -> Result<TaxProfile, AppError> {
    let id = req.id.clone().unwrap_or_else(|| Uuid::new_v4().to_string());
    let is_default_int = if req.is_default { 1 } else { 0 };
    let is_active_int = if req.is_active { 1 } else { 0 };

    let tx = conn.transaction()?;

    if req.is_default {
        // Nuimame default nuo kitų šio pardavėjo profilių
        tx.execute(
            "UPDATE tax_profiles SET is_default = 0 WHERE seller_profile_id = ?1",
            params![req.seller_profile_id],
        )?;
    }

    tx.execute(
        "INSERT INTO tax_profiles (
            id, seller_profile_id, name, rate_basis_points, scheme_code, legal_reference, is_default, is_active, version
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 1)
         ON CONFLICT(id) DO UPDATE SET
            name = excluded.name,
            rate_basis_points = excluded.rate_basis_points,
            scheme_code = excluded.scheme_code,
            legal_reference = excluded.legal_reference,
            is_default = excluded.is_default,
            is_active = excluded.is_active,
            version = version + 1",
        params![
            id,
            req.seller_profile_id,
            req.name,
            req.rate_basis_points,
            req.scheme_code,
            req.legal_reference,
            is_default_int,
            is_active_int
        ],
    )?;

    tx.commit()?;

    let mut stmt = conn.prepare(
        "SELECT id, seller_profile_id, name, rate_basis_points, scheme_code,
                legal_reference, is_default, is_active, version, created_at
         FROM tax_profiles WHERE id = ?1",
    )?;

    let profile = stmt.query_row(params![id], |row| {
        Ok(TaxProfile {
            id: row.get(0)?,
            seller_profile_id: row.get(1)?,
            name: row.get(2)?,
            rate_basis_points: row.get(3)?,
            scheme_code: row.get(4)?,
            legal_reference: row.get(5)?,
            is_default: row.get::<_, i64>(6)? != 0,
            is_active: row.get::<_, i64>(7)? != 0,
            version: row.get(8)?,
            created_at: row.get(9)?,
        })
    })?;

    Ok(profile)
}
