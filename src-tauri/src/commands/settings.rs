use crate::db::repositories::settings_repo::{get_setting, set_setting};
use crate::error::AppError;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub fn get_setting_cmd(
    state: State<'_, AppState>,
    key: String,
) -> Result<Option<String>, AppError> {
    let conn = state.conn.lock().unwrap();
    get_setting(&conn, &key)
}

#[tauri::command]
pub fn set_setting_cmd(
    state: State<'_, AppState>,
    key: String,
    value: String,
) -> Result<(), AppError> {
    let conn = state.conn.lock().unwrap();
    set_setting(&conn, &key, &value)
}

#[tauri::command]
pub fn get_app_storage_info_cmd(state: State<'_, AppState>) -> Result<serde_json::Value, AppError> {
    Ok(serde_json::json!({
        "dbPath": state.db_path.to_string_lossy(),
        "pdfDir": state.pdf_dir.to_string_lossy()
    }))
}
