use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SellerProfile {
    pub id: String,
    pub name: String,
    pub code: String, // Asmens kodas arba įmonės kodas / IV pažymos nr.
    pub vat_code: Option<String>,
    pub address: String,
    pub email: String,
    pub phone: String,
    pub iban: String,
    pub bank_name: String,
    pub is_vat_payer: bool,
    pub logo_data_url: Option<String>,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveSellerProfileRequest {
    pub id: Option<String>,
    pub name: String,
    pub code: String,
    pub vat_code: Option<String>,
    pub address: String,
    pub email: String,
    pub phone: String,
    pub iban: String,
    pub bank_name: String,
    pub is_vat_payer: bool,
    pub logo_data_url: Option<String>,
    pub is_active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Client {
    pub id: String,
    pub client_type: String, // "individual" | "company"
    pub name: String,
    pub code: Option<String>,
    pub vat_code: Option<String>,
    pub address: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub notes: Option<String>,
    pub is_archived: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveClientRequest {
    pub id: Option<String>,
    pub client_type: String,
    pub name: String,
    pub code: Option<String>,
    pub vat_code: Option<String>,
    pub address: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub notes: Option<String>,
    pub is_archived: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaxProfile {
    pub id: String,
    pub seller_profile_id: String,
    pub name: String,
    pub rate_basis_points: i64,
    pub scheme_code: String, // "STANDARD_21", "REDUCED_9", "REDUCED_5", "ZERO_0", "EXEMPT", "REVERSE_CHARGE"
    pub legal_reference: Option<String>,
    pub is_default: bool,
    pub is_active: bool,
    pub version: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveTaxProfileRequest {
    pub id: Option<String>,
    pub seller_profile_id: String,
    pub name: String,
    pub rate_basis_points: i64,
    pub scheme_code: String,
    pub legal_reference: Option<String>,
    pub is_default: bool,
    pub is_active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentSeries {
    pub id: String,
    pub seller_profile_id: String,
    pub doc_type: String, // "invoice" | "credit_note"
    pub series: String,
    pub next_number: i64,
    pub digit_count: i64,
    pub is_active: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveSeriesRequest {
    pub id: Option<String>,
    pub seller_profile_id: String,
    pub doc_type: String,
    pub series: String,
    pub next_number: i64,
    pub digit_count: i64,
    pub is_active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceItem {
    pub id: String,
    pub invoice_id: String,
    pub position: i64,
    pub description: String,
    pub unit: String,
    pub quantity_micros: i64,
    pub unit_price_cents: i64,
    pub tax_rate_basis_points: i64,
    pub subtotal_cents: i64,
    pub tax_cents: i64,
    pub total_cents: i64,
    pub tax_profile_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceItemInput {
    pub id: Option<String>,
    pub description: String,
    pub unit: String,
    pub quantity_micros: i64,
    pub unit_price_cents: i64,
    pub tax_rate_basis_points: i64,
    pub tax_profile_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Invoice {
    pub id: String,
    pub seller_profile_id: String,
    pub client_id: String,
    pub series_id: Option<String>,
    pub kind: String,   // "invoice" | "credit_note"
    pub status: String, // "draft" | "issued"
    pub series: Option<String>,
    pub number: Option<i64>,
    pub full_number: Option<String>,
    pub issue_date: String,   // YYYY-MM-DD
    pub service_date: String, // YYYY-MM-DD
    pub due_date: String,     // YYYY-MM-DD
    pub subtotal_cents: i64,
    pub tax_cents: i64,
    pub total_cents: i64,
    pub paid_cents: i64,
    pub payment_status: String, // "unpaid" | "partial" | "paid" | "overdue" | "credited"
    pub notes: Option<String>,
    pub payment_terms: Option<String>,
    pub currency: String,
    pub original_invoice_id: Option<String>,
    pub seller_snapshot_json: Option<String>,
    pub client_snapshot_json: Option<String>,
    pub tax_snapshot_json: Option<String>,
    pub canonical_hash: Option<String>,
    pub generator_version: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub issued_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceDetail {
    pub invoice: Invoice,
    pub items: Vec<InvoiceItem>,
    pub seller: Option<SellerProfile>,
    pub client: Option<Client>,
    pub credit_notes: Vec<Invoice>,
    pub payments: Vec<Payment>,
    pub original_invoice: Option<Box<Invoice>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveDraftRequest {
    pub id: Option<String>,
    pub seller_profile_id: String,
    pub client_id: String,
    pub series_id: Option<String>,
    pub issue_date: String,
    pub service_date: String,
    pub due_date: String,
    pub notes: Option<String>,
    pub payment_terms: Option<String>,
    pub items: Vec<InvoiceItemInput>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueInvoiceRequest {
    pub invoice_id: String,
    pub series_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCreditNoteRequest {
    pub original_invoice_id: String,
    pub series_id: String,
    pub issue_date: String,
    pub reason: String,
    pub items: Vec<InvoiceItemInput>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Payment {
    pub id: String,
    pub invoice_id: String,
    pub amount_cents: i64,
    pub payment_date: String,
    pub payment_method: String, // "bank_transfer" | "cash" | "card" | "other"
    pub reference_number: Option<String>,
    pub notes: Option<String>,
    pub reversal_of_payment_id: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordPaymentRequest {
    pub invoice_id: String,
    pub amount_cents: i64,
    pub payment_date: String,
    pub payment_method: String,
    pub reference_number: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReversePaymentRequest {
    pub payment_id: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceFilterQuery {
    pub seller_profile_id: Option<String>,
    pub client_id: Option<String>,
    pub status: Option<String>, // "all" | "draft" | "issued"
    pub payment_status: Option<String>, // "all" | "unpaid" | "partial" | "paid" | "overdue"
    pub kind: Option<String>,   // "all" | "invoice" | "credit_note"
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub search: Option<String>,
    pub sort_by: Option<String>, // "issue_date" | "full_number" | "total_cents" | "created_at"
    pub sort_direction: Option<String>, // "asc" | "desc"
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceListResponse {
    pub invoices: Vec<Invoice>,
    pub total_count: i64,
    pub page: i64,
    pub page_size: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardSummary {
    pub total_revenue_cents: i64,
    pub current_month_revenue_cents: i64,
    pub collected_month_cents: i64,
    pub outstanding_cents: i64,
    pub overdue_cents: i64,
    pub overdue_count: i64,
    pub total_invoices_count: i64,
    pub recent_invoices: Vec<Invoice>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonthlyRevenuePoint {
    pub month: String, // "YYYY-MM"
    pub subtotal_cents: i64,
    pub tax_cents: i64,
    pub total_cents: i64,
    pub collected_cents: i64,
    pub count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VatReportEntry {
    pub rate_basis_points: i64,
    pub scheme_code: String,
    pub net_amount_cents: i64,
    pub tax_amount_cents: i64,
    pub gross_amount_cents: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopClientReportEntry {
    pub client_id: String,
    pub client_name: String,
    pub total_cents: i64,
    pub paid_cents: i64,
    pub invoice_count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgingReportSummary {
    pub current_cents: i64, // 0-30 d.
    pub overdue_30_cents: i64, // 31-60 d.
    pub overdue_60_cents: i64, // 61-90 d.
    pub overdue_90_plus_cents: i64, // 91+ d.
    pub total_outstanding_cents: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportSummary {
    pub date_from: String,
    pub date_to: String,
    pub monthly_breakdown: Vec<MonthlyRevenuePoint>,
    pub vat_breakdown: Vec<VatReportEntry>,
    pub top_clients: Vec<TopClientReportEntry>,
    pub aging: AgingReportSummary,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupManifest {
    pub app_version: String,
    pub schema_version: i64,
    pub generator_version: String,
    pub created_at: String,
    pub db_checksum_sha256: String,
    pub total_invoices: i64,
    pub total_sellers: i64,
    pub total_clients: i64,
    pub files: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupResult {
    pub backup_path: String,
    pub file_size_bytes: u64,
    pub checksum_sha256: String,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreResult {
    pub success: bool,
    pub pre_restore_backup_path: String,
    pub restored_invoices: i64,
    pub restored_clients: i64,
    pub restored_sellers: i64,
}
