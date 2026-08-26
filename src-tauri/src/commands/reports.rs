use crate::db::repositories::report_repo::{get_dashboard_summary, get_report_summary};
use crate::domain::contracts::{DashboardSummary, ReportSummary};
use crate::error::AppError;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub fn get_dashboard_summary_cmd(
    state: State<'_, AppState>,
    seller_id: Option<String>,
) -> Result<DashboardSummary, AppError> {
    let conn = state.conn.lock().unwrap();
    get_dashboard_summary(&conn, seller_id.as_deref())
}

#[tauri::command]
pub fn get_report_summary_cmd(
    state: State<'_, AppState>,
    seller_id: Option<String>,
    date_from: String,
    date_to: String,
) -> Result<ReportSummary, AppError> {
    let conn = state.conn.lock().unwrap();
    get_report_summary(&conn, seller_id.as_deref(), &date_from, &date_to)
}
