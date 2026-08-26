use crate::db::repositories::series_repo::{list_series, save_series};
use crate::domain::contracts::{DocumentSeries, SaveSeriesRequest};
use crate::domain::numbering::validate_series_code;
use crate::error::AppError;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub fn get_series_cmd(
    state: State<'_, AppState>,
    seller_id: String,
) -> Result<Vec<DocumentSeries>, AppError> {
    let conn = state.conn.lock().unwrap();
    list_series(&conn, &seller_id)
}

#[tauri::command]
pub fn save_series_cmd(
    state: State<'_, AppState>,
    req: SaveSeriesRequest,
) -> Result<DocumentSeries, AppError> {
    validate_series_code(&req.series)?;
    let conn = state.conn.lock().unwrap();
    save_series(&conn, &req)
}
