use crate::db::repositories::invoice_repo::get_invoice_detail;
use crate::error::AppError;
use crate::pdf::render::render_invoice_pdf;
use crate::AppState;
use std::path::PathBuf;
use tauri::State;

#[tauri::command]
pub fn get_invoice_pdf_bytes_cmd(
    state: State<'_, AppState>,
    invoice_id: String,
) -> Result<Vec<u8>, AppError> {
    let conn = state.conn.lock().unwrap();
    let detail = get_invoice_detail(&conn, &invoice_id)?;
    let (bytes, _) = render_invoice_pdf(&detail)?;
    Ok(bytes)
}

#[tauri::command]
pub fn save_invoice_pdf_to_path_cmd(
    state: State<'_, AppState>,
    invoice_id: String,
    target_path: String,
) -> Result<String, AppError> {
    let conn = state.conn.lock().unwrap();
    let detail = get_invoice_detail(&conn, &invoice_id)?;
    let (bytes, _) = render_invoice_pdf(&detail)?;

    let path = PathBuf::from(&target_path);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, &bytes)?;

    Ok(target_path)
}
