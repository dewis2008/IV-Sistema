// Tipizuoti IPC modeliai ir DTOs bendram naudojimui tarp Rust ir React

export interface SellerProfile {
  id: string;
  name: string;
  code: string;
  vatCode?: string | null;
  address: string;
  email: string;
  phone: string;
  iban: string;
  bankName: string;
  isVatPayer: boolean;
  logoDataUrl?: string | null;
  isActive: boolean;
  createdAt: string;
  updatedAt: string;
}

export interface SaveSellerProfileRequest {
  id?: string | null;
  name: string;
  code: string;
  vatCode?: string | null;
  address: string;
  email: string;
  phone: string;
  iban: string;
  bankName: string;
  isVatPayer: boolean;
  logoDataUrl?: string | null;
  isActive: boolean;
}

export interface Client {
  id: string;
  clientType: 'individual' | 'company';
  name: string;
  code?: string | null;
  vatCode?: string | null;
  address: string;
  email?: string | null;
  phone?: string | null;
  notes?: string | null;
  isArchived: boolean;
  createdAt: string;
  updatedAt: string;
}

export interface SaveClientRequest {
  id?: string | null;
  clientType: 'individual' | 'company';
  name: string;
  code?: string | null;
  vatCode?: string | null;
  address: string;
  email?: string | null;
  phone?: string | null;
  notes?: string | null;
  isArchived: boolean;
}

export interface TaxProfile {
  id: string;
  sellerProfileId: string;
  name: string;
  rateBasisPoints: number; // e.g. 2100 for 21%
  schemeCode: string;
  legalReference?: string | null;
  isDefault: boolean;
  isActive: boolean;
  version: number;
  createdAt: string;
}

export interface SaveTaxProfileRequest {
  id?: string | null;
  sellerProfileId: string;
  name: string;
  rateBasisPoints: number;
  schemeCode: string;
  legalReference?: string | null;
  isDefault: boolean;
  isActive: boolean;
}

export interface DocumentSeries {
  id: string;
  sellerProfileId: string;
  docType: 'invoice' | 'credit_note';
  series: string;
  nextNumber: number;
  digitCount: number;
  isActive: boolean;
  createdAt: string;
}

export interface SaveSeriesRequest {
  id?: string | null;
  sellerProfileId: string;
  docType: 'invoice' | 'credit_note';
  series: string;
  nextNumber: number;
  digitCount: number;
  isActive: boolean;
}

export interface InvoiceItem {
  id: string;
  invoiceId: string;
  position: number;
  description: string;
  unit: string;
  quantityMicros: number; // 1_000_000 = 1 vnt.
  unitPriceCents: number;
  taxRateBasisPoints: number;
  subtotalCents: number;
  taxCents: number;
  totalCents: number;
  taxProfileId?: string | null;
}

export interface InvoiceItemInput {
  id?: string | null;
  description: string;
  unit: string;
  quantityMicros: number;
  unitPriceCents: number;
  taxRateBasisPoints: number;
  taxProfileId?: string | null;
}

export interface Invoice {
  id: string;
  sellerProfileId: string;
  clientId: string;
  seriesId?: string | null;
  kind: 'invoice' | 'credit_note';
  status: 'draft' | 'issued';
  series?: string | null;
  number?: number | null;
  fullNumber?: string | null;
  issueDate: string;
  serviceDate: string;
  dueDate: string;
  subtotalCents: number;
  taxCents: number;
  totalCents: number;
  paidCents: number;
  paymentStatus: 'unpaid' | 'partial' | 'paid' | 'overdue' | 'credited';
  notes?: string | null;
  paymentTerms?: string | null;
  currency: string;
  originalInvoiceId?: string | null;
  sellerSnapshotJson?: string | null;
  clientSnapshotJson?: string | null;
  taxSnapshotJson?: string | null;
  canonicalHash?: string | null;
  generatorVersion?: string | null;
  createdAt: string;
  updatedAt: string;
  issuedAt?: string | null;
}

export interface InvoiceDetail {
  invoice: Invoice;
  items: InvoiceItem[];
  seller?: SellerProfile | null;
  client?: Client | null;
  creditNotes: Invoice[];
  payments: Payment[];
  originalInvoice?: Invoice | null;
}

export interface SaveDraftRequest {
  id?: string | null;
  sellerProfileId: string;
  clientId: string;
  seriesId?: string | null;
  issueDate: string;
  serviceDate: string;
  dueDate: string;
  notes?: string | null;
  paymentTerms?: string | null;
  items: InvoiceItemInput[];
}

export interface IssueInvoiceRequest {
  invoiceId: string;
  seriesId: string;
}

export interface CreateCreditNoteRequest {
  originalInvoiceId: string;
  seriesId: string;
  issueDate: string;
  reason: string;
  items: InvoiceItemInput[];
}

export interface Payment {
  id: string;
  invoiceId: string;
  amountCents: number;
  paymentDate: string;
  paymentMethod: 'bank_transfer' | 'cash' | 'card' | 'other';
  referenceNumber?: string | null;
  notes?: string | null;
  reversalOfPaymentId?: string | null;
  createdAt: string;
}

export interface RecordPaymentRequest {
  invoiceId: string;
  amountCents: number;
  paymentDate: string;
  paymentMethod: 'bank_transfer' | 'cash' | 'card' | 'other';
  referenceNumber?: string | null;
  notes?: string | null;
}

export interface ReversePaymentRequest {
  paymentId: string;
  reason: string;
}

export interface InvoiceFilterQuery {
  sellerProfileId?: string | null;
  clientId?: string | null;
  status?: string | null;
  paymentStatus?: string | null;
  kind?: string | null;
  dateFrom?: string | null;
  dateTo?: string | null;
  search?: string | null;
  sortBy?: string | null;
  sortDirection?: string | null;
  page?: number | null;
  pageSize?: number | null;
}

export interface InvoiceListResponse {
  invoices: Invoice[];
  totalCount: number;
  page: number;
  pageSize: number;
}

export interface DashboardSummary {
  totalRevenueCents: number;
  currentMonthRevenueCents: number;
  collectedMonthCents: number;
  outstandingCents: number;
  overdueCents: number;
  overdueCount: number;
  totalInvoicesCount: number;
  recentInvoices: Invoice[];
}

export interface MonthlyRevenuePoint {
  month: string;
  subtotalCents: number;
  taxCents: number;
  totalCents: number;
  collectedCents: number;
  count: number;
}

export interface VatReportEntry {
  rateBasisPoints: number;
  schemeCode: string;
  netAmountCents: number;
  taxAmountCents: number;
  grossAmountCents: number;
}

export interface TopClientReportEntry {
  clientId: string;
  clientName: string;
  totalCents: number;
  paidCents: number;
  invoiceCount: number;
}

export interface AgingReportSummary {
  currentCents: number;
  overdue30Cents: number;
  overdue60Cents: number;
  overdue90PlusCents: number;
  totalOutstandingCents: number;
}

export interface ReportSummary {
  dateFrom: string;
  dateTo: string;
  monthlyBreakdown: MonthlyRevenuePoint[];
  vatBreakdown: VatReportEntry[];
  topClients: TopClientReportEntry[];
  aging: AgingReportSummary;
}

export interface BackupResult {
  backupPath: string;
  fileSizeBytes: number;
  checksumSha256: string;
  createdAt: string;
}

export interface RestoreResult {
  success: boolean;
  preRestoreBackupPath: string;
  restoredInvoices: number;
  restoredClients: number;
  restoredSellers: number;
}
