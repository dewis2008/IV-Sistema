use crate::domain::contracts::{SaveSellerProfileRequest, SellerProfile};
use crate::error::AppError;
use rusqlite::{params, Connection};
use uuid::Uuid;

pub fn list_sellers(conn: &Connection) -> Result<Vec<SellerProfile>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, name, code, vat_code, address, email, phone, iban, bank_name,
                is_vat_payer, logo_data_url, is_active, created_at, updated_at
         FROM seller_profiles
         ORDER BY is_active DESC, name ASC",
    )?;

    let sellers = stmt
        .query_map([], |row| {
            Ok(SellerProfile {
                id: row.get(0)?,
                name: row.get(1)?,
                code: row.get(2)?,
                vat_code: row.get(3)?,
                address: row.get(4)?,
                email: row.get(5)?,
                phone: row.get(6)?,
                iban: row.get(7)?,
                bank_name: row.get(8)?,
                is_vat_payer: row.get::<_, i64>(9)? != 0,
                logo_data_url: row.get(10)?,
                is_active: row.get::<_, i64>(11)? != 0,
                created_at: row.get(12)?,
                updated_at: row.get(13)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(sellers)
}

pub fn get_seller_by_id(conn: &Connection, id: &str) -> Result<SellerProfile, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, name, code, vat_code, address, email, phone, iban, bank_name,
                is_vat_payer, logo_data_url, is_active, created_at, updated_at
         FROM seller_profiles
         WHERE id = ?1",
    )?;

    let seller = stmt
        .query_row(params![id], |row| {
            Ok(SellerProfile {
                id: row.get(0)?,
                name: row.get(1)?,
                code: row.get(2)?,
                vat_code: row.get(3)?,
                address: row.get(4)?,
                email: row.get(5)?,
                phone: row.get(6)?,
                iban: row.get(7)?,
                bank_name: row.get(8)?,
                is_vat_payer: row.get::<_, i64>(9)? != 0,
                logo_data_url: row.get(10)?,
                is_active: row.get::<_, i64>(11)? != 0,
                created_at: row.get(12)?,
                updated_at: row.get(13)?,
            })
        })
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => {
                AppError::NotFound(format!("Pardavėjas su ID {} nerastas", id))
            }
            other => AppError::Database(other),
        })?;

    Ok(seller)
}

pub fn save_seller(
    conn: &mut Connection,
    req: &SaveSellerProfileRequest,
) -> Result<SellerProfile, AppError> {
    let id = req.id.clone().unwrap_or_else(|| Uuid::new_v4().to_string());
    let is_vat_payer_int = if req.is_vat_payer { 1 } else { 0 };
    let is_active_int = if req.is_active { 1 } else { 0 };

    conn.execute(
        "INSERT INTO seller_profiles (
            id, name, code, vat_code, address, email, phone, iban, bank_name,
            is_vat_payer, logo_data_url, is_active, updated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
         ON CONFLICT(id) DO UPDATE SET
            name = excluded.name,
            code = excluded.code,
            vat_code = excluded.vat_code,
            address = excluded.address,
            email = excluded.email,
            phone = excluded.phone,
            iban = excluded.iban,
            bank_name = excluded.bank_name,
            is_vat_payer = excluded.is_vat_payer,
            logo_data_url = excluded.logo_data_url,
            is_active = excluded.is_active,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
        params![
            id,
            req.name,
            req.code,
            req.vat_code,
            req.address,
            req.email,
            req.phone,
            req.iban,
            req.bank_name,
            is_vat_payer_int,
            req.logo_data_url,
            is_active_int
        ],
    )?;

    // Jei tai naujas pardavėjas, sukuriame numatytąją dokumentų seriją ir mokesčių profilį
    if req.id.is_none() {
        let series_id = Uuid::new_v4().to_string();
        conn.execute(
            "INSERT OR IGNORE INTO document_series (id, seller_profile_id, doc_type, series, next_number, digit_count, is_active)
             VALUES (?1, ?2, 'invoice', 'IV', 1, 4, 1)",
            params![series_id, id],
        )?;

        let credit_series_id = Uuid::new_v4().to_string();
        conn.execute(
            "INSERT OR IGNORE INTO document_series (id, seller_profile_id, doc_type, series, next_number, digit_count, is_active)
             VALUES (?1, ?2, 'credit_note', 'KS', 1, 4, 1)",
            params![credit_series_id, id],
        )?;

        let tax_id = Uuid::new_v4().to_string();
        let rate_bp = if req.is_vat_payer { 2100 } else { 0 };
        let scheme = if req.is_vat_payer { "STANDARD_21" } else { "ZERO_0" };
        let tax_name = if req.is_vat_payer { "Standartinis PVM 21%" } else { "Ne PVM objektas (0%)" };
        let legal_ref = if req.is_vat_payer { None } else { Some("PVM neapmokestinama pagal PVMĮ nuostatas") };

        conn.execute(
            "INSERT OR IGNORE INTO tax_profiles (id, seller_profile_id, name, rate_basis_points, scheme_code, legal_reference, is_default, is_active)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, 1)",
            params![tax_id, id, tax_name, rate_bp, scheme, legal_ref],
        )?;
    }

    get_seller_by_id(conn, &id)
}
