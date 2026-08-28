use crate::db::repositories::client_repo::list_clients;
use crate::db::repositories::invoice_repo::list_invoices;
use crate::domain::contracts::InvoiceFilterQuery;
use crate::domain::xlsx::{export_clients_to_xlsx, export_invoices_to_xlsx};
use crate::error::AppError;
use crate::AppState;
use std::path::PathBuf;
use tauri::State;

#[tauri::command]
pub fn export_invoices_xlsx_cmd(
    state: State<'_, AppState>,
    query: InvoiceFilterQuery,
    target_path: String,
) -> Result<String, AppError> {
    let conn = state.conn.lock().unwrap();
    let mut all_query = query;
    all_query.page = Some(1);
    all_query.page_size = Some(100000);

    let res = list_invoices(&conn, &all_query)?;
    let path = PathBuf::from(&target_path);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    export_invoices_to_xlsx(&res.invoices, &path).map_err(|error| {
        AppError::InvalidOperation(format!("Nepavyko sukurti Excel failo: {error}"))
    })?;

    Ok(target_path)
}

#[tauri::command]
pub fn export_clients_xlsx_cmd(
    state: State<'_, AppState>,
    target_path: String,
) -> Result<String, AppError> {
    let conn = state.conn.lock().unwrap();
    let clients = list_clients(&conn, true)?;
    let path = PathBuf::from(&target_path);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    export_clients_to_xlsx(&clients, &path).map_err(|error| {
        AppError::InvalidOperation(format!("Nepavyko sukurti Excel failo: {error}"))
    })?;

    Ok(target_path)
}
