use crate::db::repositories::invoice_repo::{
    create_credit_note, delete_invoice, get_invoice_detail, issue_invoice, list_invoices,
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
pub fn delete_invoice_cmd(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    let mut conn = state.conn.lock().unwrap();
    delete_invoice(&mut conn, &id)
}

#[tauri::command]
pub fn issue_invoice_cmd(
    state: State<'_, AppState>,
    req: IssueInvoiceRequest,
) -> Result<InvoiceDetail, AppError> {
    let mut conn = state.conn.lock().unwrap();
    let detail = issue_invoice(&mut conn, &req.invoice_id, &req.series_id)?;

    // Sugeneruojame PDF ir išsaugome
    match crate::pdf::render::render_invoice_pdf(&detail) {
        Ok((pdf_bytes, sha256_hex)) => {
            let pdf_filename = format!("{}.pdf", detail.invoice.id);
            let pdf_path = state.pdf_dir.join(&pdf_filename);
            if let Some(p) = pdf_path.parent() {
                if let Err(e) = std::fs::create_dir_all(p) {
                    eprintln!("[IV Sistema] Įspėjimas: Nepavyko sukurti PDF katalogo: {:?}", e);
                }
            }
            if let Err(e) = std::fs::write(&pdf_path, &pdf_bytes) {
                eprintln!("[IV Sistema] Įspėjimas: Nepavyko įrašyti PDF failo {}: {:?}", pdf_filename, e);
            }

            let doc_id = uuid::Uuid::new_v4().to_string();
            if let Err(e) = conn.execute(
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
            ) {
                eprintln!("[IV Sistema] Įspėjimas: Nepavyko išsaugoti generated_documents įrašo: {:?}", e);
            }
        }
        Err(e) => {
            eprintln!("[IV Sistema] Įspėjimas: Nepavyko sugeneruoti PDF po sąskaitos išrašymo: {:?}", e);
        }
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
    match crate::pdf::render::render_invoice_pdf(&detail) {
        Ok((pdf_bytes, sha256_hex)) => {
            let pdf_filename = format!("{}.pdf", detail.invoice.id);
            let pdf_path = state.pdf_dir.join(&pdf_filename);
            if let Some(p) = pdf_path.parent() {
                if let Err(e) = std::fs::create_dir_all(p) {
                    eprintln!("[IV Sistema] Įspėjimas: Nepavyko sukurti PDF katalogo: {:?}", e);
                }
            }
            if let Err(e) = std::fs::write(&pdf_path, &pdf_bytes) {
                eprintln!("[IV Sistema] Įspėjimas: Nepavyko įrašyti PDF failo {}: {:?}", pdf_filename, e);
            }

            let doc_id = uuid::Uuid::new_v4().to_string();
            if let Err(e) = conn.execute(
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
            ) {
                eprintln!("[IV Sistema] Įspėjimas: Nepavyko išsaugoti generated_documents įrašo: {:?}", e);
            }
        }
        Err(e) => {
            eprintln!("[IV Sistema] Įspėjimas: Nepavyko sugeneruoti PDF po kreditinės sąskaitos išrašymo: {:?}", e);
        }
    }

    Ok(detail)
}
