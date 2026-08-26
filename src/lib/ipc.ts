import { invoke } from '@tauri-apps/api/core';
import type {
  Client,
  DashboardSummary,
  DocumentSeries,
  InvoiceDetail,
  InvoiceFilterQuery,
  InvoiceListResponse,
  Payment,
  ReportSummary,
  SaveClientRequest,
  SaveDraftRequest,
  SaveSellerProfileRequest,
  SaveSeriesRequest,
  SaveTaxProfileRequest,
  SellerProfile,
  TaxProfile,
  BackupResult,
  RestoreResult,
} from '../bindings/api';

export interface AppErrorPayload {
  code: string;
  message: string;
}

// Tikriname, ar veikiame Tauri aplinkoje
export const isTauri = (): boolean => {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
};

// Saugus invoke iškvietimas su klaidų normalizavimu
async function safeInvoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (err: unknown) {
    if (typeof err === 'object' && err !== null && 'message' in err) {
      throw err;
    }
    throw new Error(String(err));
  }
}

// ----------------- SELLERS -----------------
export const getSellers = () => safeInvoke<SellerProfile[]>('get_sellers_cmd');
export const getSeller = (id: string) => safeInvoke<SellerProfile>('get_seller_cmd', { id });
export const saveSeller = (req: SaveSellerProfileRequest) =>
  safeInvoke<SellerProfile>('save_seller_cmd', { req });

// ----------------- CLIENTS -----------------
export const getClients = (includeArchived?: boolean) =>
  safeInvoke<Client[]>('get_clients_cmd', { includeArchived });
export const getClient = (id: string) => safeInvoke<Client>('get_client_cmd', { id });
export const saveClient = (req: SaveClientRequest) =>
  safeInvoke<Client>('save_client_cmd', { req });
export const archiveClient = (id: string, archived: boolean) =>
  safeInvoke<void>('archive_client_cmd', { id, archived });

// ----------------- TAX PROFILES -----------------
export const getTaxProfiles = (sellerId: string) =>
  safeInvoke<TaxProfile[]>('get_tax_profiles_cmd', { sellerId });
export const saveTaxProfile = (req: SaveTaxProfileRequest) =>
  safeInvoke<TaxProfile>('save_tax_profile_cmd', { req });

// ----------------- SERIES -----------------
export const getSeries = (sellerId: string) =>
  safeInvoke<DocumentSeries[]>('get_series_cmd', { sellerId });
export const saveSeries = (req: SaveSeriesRequest) =>
  safeInvoke<DocumentSeries>('save_series_cmd', { req });

// ----------------- INVOICES -----------------
export const getInvoices = (query: InvoiceFilterQuery) =>
  safeInvoke<InvoiceListResponse>('get_invoices_cmd', { query });
export const getInvoiceDetail = (id: string) =>
  safeInvoke<InvoiceDetail>('get_invoice_detail_cmd', { id });
export const saveDraft = (req: SaveDraftRequest) =>
  safeInvoke<InvoiceDetail>('save_draft_cmd', { req });
export const deleteDraft = (id: string) =>
  safeInvoke<void>('delete_draft_cmd', { id });
export const issueInvoice = (invoiceId: string, seriesId: string) =>
  safeInvoke<InvoiceDetail>('issue_invoice_cmd', { req: { invoiceId, seriesId } });
export const createCreditNote = (req: {
  originalInvoiceId: string;
  seriesId: string;
  issueDate: string;
  reason: string;
  items: unknown[];
}) => safeInvoke<InvoiceDetail>('create_credit_note_cmd', { req });

// ----------------- PAYMENTS -----------------
export const getPaymentsByInvoice = (invoiceId: string) =>
  safeInvoke<Payment[]>('get_payments_by_invoice_cmd', { invoiceId });
export const recordPayment = (req: {
  invoiceId: string;
  amountCents: number;
  paymentDate: string;
  paymentMethod: string;
  referenceNumber?: string | null;
  notes?: string | null;
}) => safeInvoke<Payment>('record_payment_cmd', { req });
export const reversePayment = (req: { paymentId: string; reason: string }) =>
  safeInvoke<Payment>('reverse_payment_cmd', { req });

// ----------------- REPORTS & DASHBOARD -----------------
export const getDashboardSummary = (sellerId?: string | null) =>
  safeInvoke<DashboardSummary>('get_dashboard_summary_cmd', { sellerId });
export const getReportSummary = (sellerId: string | null, dateFrom: string, dateTo: string) =>
  safeInvoke<ReportSummary>('get_report_summary_cmd', { sellerId, dateFrom, dateTo });

// ----------------- PDF -----------------
export const getInvoicePdfBytes = (invoiceId: string) =>
  safeInvoke<number[]>('get_invoice_pdf_bytes_cmd', { invoiceId });
export const saveInvoicePdfToPath = (invoiceId: string, targetPath: string) =>
  safeInvoke<string>('save_invoice_pdf_to_path_cmd', { invoiceId, targetPath });

// ----------------- BACKUP & RESTORE -----------------
export const createBackup = (targetPath: string, password: string) =>
  safeInvoke<BackupResult>('create_backup_cmd', { targetPath, password });
export const restoreBackup = (backupFilePath: string, password: string) =>
  safeInvoke<RestoreResult>('restore_backup_cmd', { backupFilePath, password });

// ----------------- CSV EXPORTS -----------------
export const exportInvoicesCsv = (query: InvoiceFilterQuery, targetPath: string) =>
  safeInvoke<string>('export_invoices_csv_cmd', { query, targetPath });
export const exportClientsCsv = (targetPath: string) =>
  safeInvoke<string>('export_clients_csv_cmd', { targetPath });

// ----------------- SETTINGS -----------------
export const getSetting = (key: string) =>
  safeInvoke<string | null>('get_setting_cmd', { key });
export const setSetting = (key: string, value: string) =>
  safeInvoke<void>('set_setting_cmd', { key, value });
export const getAppStorageInfo = () =>
  safeInvoke<{ dbPath: string; pdfDir: string }>('get_app_storage_info_cmd');
