use crate::db::repositories::seller_repo::{get_seller_by_id, list_sellers, save_seller};
use crate::domain::contracts::{SaveSellerProfileRequest, SellerProfile};
use crate::domain::seller::{validate_iban_lt, validate_vat_code_lt};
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
    if let Some(ref vat) = req.vat_code {
        if !vat.trim().is_empty() {
            validate_vat_code_lt(vat)?;
        }
    }

    let mut conn = state.conn.lock().unwrap();
    save_seller(&mut conn, &req)
}
