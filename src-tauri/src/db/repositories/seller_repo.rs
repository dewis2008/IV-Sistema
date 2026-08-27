use crate::domain::contracts::{SaveSellerProfileRequest, SellerProfile, TaxProfile};
use crate::error::AppError;
use rusqlite::{params, Connection};
use uuid::Uuid;

pub fn list_sellers(conn: &Connection) -> Result<Vec<SellerProfile>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, name, code, address, email, phone, iban, bank_name,
                logo_data_url, is_active, created_at, updated_at, default_hourly_rate_cents, is_health_insured, income_recognition,
                minimum_psd_months, pension_accumulation_3_percent, vsd_exempt
         FROM seller_profiles
         ORDER BY is_active DESC, name ASC",
    )?;

    let sellers = stmt
        .query_map([], |row| {
            Ok(SellerProfile {
                id: row.get(0)?,
                name: row.get(1)?,
                code: row.get(2)?,
                address: row.get(3)?,
                email: row.get(4)?,
                phone: row.get(5)?,
                iban: row.get(6)?,
                bank_name: row.get(7)?,
                logo_data_url: row.get(8)?,
                is_active: row.get::<_, i64>(9)? != 0,
                created_at: row.get(10)?,
                updated_at: row.get(11)?,
                default_hourly_rate_cents: row.get(12)?,
                is_health_insured: row.get::<_, i64>(13)? != 0,
                income_recognition: row.get(14)?,
                tax_profile: TaxProfile {
                    minimum_psd_months: row.get(15)?,
                    pension_accumulation_3_percent: row.get::<_, i64>(16)? != 0,
                    vsd_exempt: row.get::<_, i64>(17)? != 0,
                },
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(sellers)
}

pub fn get_seller_by_id(conn: &Connection, id: &str) -> Result<SellerProfile, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, name, code, address, email, phone, iban, bank_name,
                logo_data_url, is_active, created_at, updated_at, default_hourly_rate_cents, is_health_insured, income_recognition,
                minimum_psd_months, pension_accumulation_3_percent, vsd_exempt
         FROM seller_profiles
         WHERE id = ?1",
    )?;

    let seller = stmt
        .query_row(params![id], |row| {
            Ok(SellerProfile {
                id: row.get(0)?,
                name: row.get(1)?,
                code: row.get(2)?,
                address: row.get(3)?,
                email: row.get(4)?,
                phone: row.get(5)?,
                iban: row.get(6)?,
                bank_name: row.get(7)?,
                logo_data_url: row.get(8)?,
                is_active: row.get::<_, i64>(9)? != 0,
                created_at: row.get(10)?,
                updated_at: row.get(11)?,
                default_hourly_rate_cents: row.get(12)?,
                is_health_insured: row.get::<_, i64>(13)? != 0,
                income_recognition: row.get(14)?,
                tax_profile: TaxProfile {
                    minimum_psd_months: row.get(15)?,
                    pension_accumulation_3_percent: row.get::<_, i64>(16)? != 0,
                    vsd_exempt: row.get::<_, i64>(17)? != 0,
                },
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
    crate::domain::seller::validate_iban_lt(&req.iban)?;
    crate::domain::seller::validate_income_recognition(&req.income_recognition)?;

    if let Some(ref existing_id) = req.id {
        match get_seller_by_id(conn, existing_id) {
            Ok(existing) => {
                crate::domain::seller::validate_income_recognition_transition(
                    &existing.income_recognition,
                    &req.income_recognition,
                )?;
            }
            Err(AppError::NotFound(_)) => {}
            Err(e) => return Err(e),
        }
    }

    let id = req.id.clone().unwrap_or_else(|| Uuid::new_v4().to_string());
    let is_active_int = if req.is_active { 1 } else { 0 };
    let is_health_insured_int = if req.is_health_insured { 1 } else { 0 };
    let tax_profile = req.tax_profile.clone().unwrap_or(TaxProfile {
        minimum_psd_months: if req.is_health_insured { 0 } else { 12 },
        ..TaxProfile::default()
    });

    crate::domain::seller::validate_tax_profile(&tax_profile)?;

    conn.execute(
        "INSERT INTO seller_profiles (
            id, name, code, address, email, phone, iban, bank_name,
            logo_data_url, is_active, default_hourly_rate_cents, is_health_insured, income_recognition,
            minimum_psd_months, pension_accumulation_3_percent, vsd_exempt, updated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
         ON CONFLICT(id) DO UPDATE SET
            name = excluded.name,
            code = excluded.code,
            address = excluded.address,
            email = excluded.email,
            phone = excluded.phone,
            iban = excluded.iban,
            bank_name = excluded.bank_name,
            logo_data_url = excluded.logo_data_url,
            is_active = excluded.is_active,
            default_hourly_rate_cents = excluded.default_hourly_rate_cents,
            is_health_insured = excluded.is_health_insured,
            income_recognition = excluded.income_recognition,
            minimum_psd_months = excluded.minimum_psd_months,
            pension_accumulation_3_percent = excluded.pension_accumulation_3_percent,
            vsd_exempt = excluded.vsd_exempt,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
        params![
            id,
            req.name,
            req.code,
            req.address,
            req.email,
            req.phone,
            req.iban,
            req.bank_name,
            req.logo_data_url,
            is_active_int,
            req.default_hourly_rate_cents,
            is_health_insured_int,
            req.income_recognition,
            tax_profile.minimum_psd_months,
            if tax_profile.pension_accumulation_3_percent { 1 } else { 0 },
            if tax_profile.vsd_exempt { 1 } else { 0 }
        ],
    )?;

    // Jei tai naujas pardavėjas, sukuriame numatytąsias dokumentų serijas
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
    }

    get_seller_by_id(conn, &id)
}
