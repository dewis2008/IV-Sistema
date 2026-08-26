use crate::db::repositories::client_repo::{
    get_client_by_id, list_clients, save_client, set_client_archived,
};
use crate::domain::client::{validate_client_address, validate_client_name};
use crate::domain::contracts::{Client, SaveClientRequest};
use crate::domain::seller::validate_vat_code_lt;
use crate::error::AppError;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub fn get_clients_cmd(
    state: State<'_, AppState>,
    include_archived: Option<bool>,
) -> Result<Vec<Client>, AppError> {
    let conn = state.conn.lock().unwrap();
    list_clients(&conn, include_archived.unwrap_or(false))
}

#[tauri::command]
pub fn get_client_cmd(state: State<'_, AppState>, id: String) -> Result<Client, AppError> {
    let conn = state.conn.lock().unwrap();
    get_client_by_id(&conn, &id)
}

#[tauri::command]
pub fn save_client_cmd(
    state: State<'_, AppState>,
    req: SaveClientRequest,
) -> Result<Client, AppError> {
    validate_client_name(&req.name)?;
    validate_client_address(&req.address)?;
    if let Some(ref vat) = req.vat_code {
        if !vat.trim().is_empty() {
            validate_vat_code_lt(vat)?;
        }
    }

    let conn = state.conn.lock().unwrap();
    save_client(&conn, &req)
}

#[tauri::command]
pub fn archive_client_cmd(
    state: State<'_, AppState>,
    id: String,
    archived: bool,
) -> Result<(), AppError> {
    let conn = state.conn.lock().unwrap();
    set_client_archived(&conn, &id, archived)
}
