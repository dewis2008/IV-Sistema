use crate::db::repositories::client_repo::list_clients;
use crate::db::repositories::invoice_repo::list_invoices;
use crate::domain::contracts::InvoiceFilterQuery;
use crate::domain::csv::{export_clients_to_csv, export_invoices_to_csv};
use crate::error::AppError;
use crate::AppState;
use std::path::PathBuf;
use tauri::State;

#[tauri::command]
pub fn export_invoices_csv_cmd(
    state: State<'_, AppState>,
    query: InvoiceFilterQuery,
    target_path: String,
) -> Result<String, AppError> {
    let conn = state.conn.lock().unwrap();
    let mut all_query = query;
    all_query.page = Some(1);
    all_query.page_size = Some(100000);

    let res = list_invoices(&conn, &all_query)?;
    let csv_content = export_invoices_to_csv(&res.invoices);

    let path = PathBuf::from(&target_path);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, csv_content.as_bytes())?;

    Ok(target_path)
}

#[tauri::command]
pub fn export_clients_csv_cmd(
    state: State<'_, AppState>,
    target_path: String,
) -> Result<String, AppError> {
    let conn = state.conn.lock().unwrap();
    let clients = list_clients(&conn, true)?;
    let csv_content = export_clients_to_csv(&clients);

    let path = PathBuf::from(&target_path);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, csv_content.as_bytes())?;

    Ok(target_path)
}
