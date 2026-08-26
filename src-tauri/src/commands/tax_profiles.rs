use crate::db::repositories::tax_profile_repo::{list_tax_profiles, save_tax_profile};
use crate::domain::contracts::{SaveTaxProfileRequest, TaxProfile};
use crate::domain::tax_profile::validate_tax_profile;
use crate::error::AppError;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub fn get_tax_profiles_cmd(
    state: State<'_, AppState>,
    seller_id: String,
) -> Result<Vec<TaxProfile>, AppError> {
    let conn = state.conn.lock().unwrap();
    list_tax_profiles(&conn, &seller_id)
}

#[tauri::command]
pub fn save_tax_profile_cmd(
    state: State<'_, AppState>,
    req: SaveTaxProfileRequest,
) -> Result<TaxProfile, AppError> {
    validate_tax_profile(&req.name, req.rate_basis_points)?;
    let mut conn = state.conn.lock().unwrap();
    save_tax_profile(&mut conn, &req)
}
