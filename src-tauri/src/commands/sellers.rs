use crate::db::repositories::seller_repo::{get_seller_by_id, list_sellers, save_seller};
use crate::domain::contracts::{SaveSellerProfileRequest, SellerProfile};
use crate::domain::seller::{validate_iban_lt, validate_income_recognition, validate_tax_profile};
use crate::error::AppError;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub fn get_sellers_cmd(state: State<'_, AppState>) -> Result<Vec<SellerProfile>, AppError> {
    let conn = state.conn.lock().unwrap();
    list_sellers(&conn)
}

#[tauri::command]
pub fn get_seller_cmd(state: State<'_, AppState>, id: String) -> Result<SellerProfile, AppError> {
    let conn = state.conn.lock().unwrap();
    get_seller_by_id(&conn, &id)
}

#[tauri::command]
pub fn save_seller_cmd(
    state: State<'_, AppState>,
    req: SaveSellerProfileRequest,
) -> Result<SellerProfile, AppError> {
    validate_iban_lt(&req.iban)?;
    validate_income_recognition(&req.income_recognition)?;
    if let Some(tax_profile) = &req.tax_profile {
        validate_tax_profile(tax_profile)?;
    }

    let mut conn = state.conn.lock().unwrap();
    save_seller(&mut conn, &req)
}
