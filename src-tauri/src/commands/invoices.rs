use crate::db::repositories::invoice_repo::{
    create_credit_note, delete_draft, get_invoice_detail, issue_invoice, list_invoices,
    save_draft,
};
use crate::domain::contracts::{
    CreateCreditNoteRequest, InvoiceDetail, InvoiceFilterQuery, InvoiceListResponse,
    IssueInvoiceRequest, SaveDraftRequest,
};
use crate::error::AppError;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub fn get_invoices_cmd(
    state: State<'_, AppState>,
    query: InvoiceFilterQuery,
) -> Result<InvoiceListResponse, AppError> {
    let conn = state.conn.lock().unwrap();
    list_invoices(&conn, &query)
}

#[tauri::command]
pub fn get_invoice_detail_cmd(
    state: State<'_, AppState>,
    id: String,
) -> Result<InvoiceDetail, AppError> {
    let conn = state.conn.lock().unwrap();
    get_invoice_detail(&conn, &id)
}

#[tauri::command]
pub fn save_draft_cmd(
    state: State<'_, AppState>,
    req: SaveDraftRequest,
) -> Result<InvoiceDetail, AppError> {
    let mut conn = state.conn.lock().unwrap();
    save_draft(&mut conn, &req)
}

#[tauri::command]
pub fn delete_draft_cmd(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    let conn = state.conn.lock().unwrap();
    delete_draft(&conn, &id)
}

#[tauri::command]
pub fn issue_invoice_cmd(
    state: State<'_, AppState>,
    req: IssueInvoiceRequest,
) -> Result<InvoiceDetail, AppError> {
    let mut conn = state.conn.lock().unwrap();
    let detail = issue_invoice(&mut conn, &req.invoice_id, &req.series_id)?;

    // Sugeneruojame PDF ir išsaugome
    if let Ok((pdf_bytes, sha256_hex)) = crate::pdf::render::render_invoice_pdf(&detail) {
        let pdf_filename = format!("{}.pdf", detail.invoice.id);
        let pdf_path = state.pdf_dir.join(&pdf_filename);
        if let Some(p) = pdf_path.parent() {
            let _ = std::fs::create_dir_all(p);
        }
        let _ = std::fs::write(&pdf_path, &pdf_bytes);

        let doc_id = uuid::Uuid::new_v4().to_string();
        let _ = conn.execute(
            "INSERT OR REPLACE INTO generated_documents (id, invoice_id, file_path, canonical_hash, pdf_sha256, generator_version)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                doc_id,
                detail.invoice.id,
                pdf_filename,
                detail.invoice.canonical_hash.as_deref().unwrap_or(""),
                sha256_hex,
                crate::domain::invoice::GENERATOR_VERSION
            ],
        );
    }

    Ok(detail)
}

#[tauri::command]
pub fn create_credit_note_cmd(
    state: State<'_, AppState>,
    req: CreateCreditNoteRequest,
) -> Result<InvoiceDetail, AppError> {
    let mut conn = state.conn.lock().unwrap();
    let detail = create_credit_note(&mut conn, &req)?;

    // Sugeneruojame PDF ir išsaugome
    if let Ok((pdf_bytes, sha256_hex)) = crate::pdf::render::render_invoice_pdf(&detail) {
        let pdf_filename = format!("{}.pdf", detail.invoice.id);
        let pdf_path = state.pdf_dir.join(&pdf_filename);
        if let Some(p) = pdf_path.parent() {
            let _ = std::fs::create_dir_all(p);
        }
        let _ = std::fs::write(&pdf_path, &pdf_bytes);

        let doc_id = uuid::Uuid::new_v4().to_string();
        let _ = conn.execute(
            "INSERT OR REPLACE INTO generated_documents (id, invoice_id, file_path, canonical_hash, pdf_sha256, generator_version)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                doc_id,
                detail.invoice.id,
                pdf_filename,
                detail.invoice.canonical_hash.as_deref().unwrap_or(""),
                sha256_hex,
                crate::domain::invoice::GENERATOR_VERSION
            ],
        );
    }

    Ok(detail)
}
