use crate::backup::archive::create_backup;
use crate::backup::restore::restore_backup;
use crate::domain::contracts::{BackupResult, RestoreResult};
use crate::error::AppError;
use crate::AppState;
use std::path::PathBuf;
use tauri::State;

#[tauri::command]
pub fn create_backup_cmd(
    state: State<'_, AppState>,
    target_path: String,
    password: String,
) -> Result<BackupResult, AppError> {
    let conn = state.conn.lock().unwrap();
    let target = PathBuf::from(&target_path);
    create_backup(&conn, &state.pdf_dir, &target, &password)
}

#[tauri::command]
pub fn restore_backup_cmd(
    state: State<'_, AppState>,
    backup_file_path: String,
    password: String,
) -> Result<RestoreResult, AppError> {
    let mut conn = state.conn.lock().unwrap();
    let backup_path = PathBuf::from(&backup_file_path);
    let (res, new_conn) = restore_backup(
        &conn,
        &state.db_path,
        &state.pdf_dir,
        &backup_path,
        &password,
    )?;
    *conn = new_conn;
    Ok(res)
}
