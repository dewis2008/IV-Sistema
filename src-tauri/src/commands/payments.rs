use crate::db::repositories::payment_repo::{
    list_payments_by_invoice, record_payment, reverse_payment,
};
use crate::domain::contracts::{Payment, RecordPaymentRequest, ReversePaymentRequest};
use crate::error::AppError;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub fn get_payments_by_invoice_cmd(
    state: State<'_, AppState>,
    invoice_id: String,
) -> Result<Vec<Payment>, AppError> {
    let conn = state.conn.lock().unwrap();
    list_payments_by_invoice(&conn, &invoice_id)
}

#[tauri::command]
pub fn record_payment_cmd(
    state: State<'_, AppState>,
    req: RecordPaymentRequest,
) -> Result<Payment, AppError> {
    let mut conn = state.conn.lock().unwrap();
    record_payment(&mut conn, &req)
}

#[tauri::command]
pub fn reverse_payment_cmd(
    state: State<'_, AppState>,
    req: ReversePaymentRequest,
) -> Result<Payment, AppError> {
    let mut conn = state.conn.lock().unwrap();
    reverse_payment(&mut conn, &req)
}
