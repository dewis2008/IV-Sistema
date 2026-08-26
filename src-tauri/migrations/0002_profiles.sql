-- Migracija 0002: Pardavėjų, klientų, mokesčių ir serijų lentelės

CREATE TABLE IF NOT EXISTS seller_profiles (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    code TEXT NOT NULL,
    vat_code TEXT,
    address TEXT NOT NULL,
    email TEXT NOT NULL,
    phone TEXT NOT NULL,
    iban TEXT NOT NULL,
    bank_name TEXT NOT NULL,
    is_vat_payer INTEGER NOT NULL DEFAULT 0,
    logo_data_url TEXT,
    is_active INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

CREATE TABLE IF NOT EXISTS clients (
    id TEXT PRIMARY KEY,
    client_type TEXT NOT NULL DEFAULT 'company', -- 'individual' | 'company'
    name TEXT NOT NULL,
    code TEXT,
    vat_code TEXT,
    address TEXT NOT NULL,
    email TEXT,
    phone TEXT,
    notes TEXT,
    is_archived INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

CREATE TABLE IF NOT EXISTS tax_profiles (
    id TEXT PRIMARY KEY,
    seller_profile_id TEXT NOT NULL,
    name TEXT NOT NULL,
    rate_basis_points INTEGER NOT NULL DEFAULT 0,
    scheme_code TEXT NOT NULL DEFAULT 'STANDARD_21',
    legal_reference TEXT,
    is_default INTEGER NOT NULL DEFAULT 0,
    is_active INTEGER NOT NULL DEFAULT 1,
    version INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    FOREIGN KEY (seller_profile_id) REFERENCES seller_profiles(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS document_series (
    id TEXT PRIMARY KEY,
    seller_profile_id TEXT NOT NULL,
    doc_type TEXT NOT NULL DEFAULT 'invoice', -- 'invoice' | 'credit_note'
    series TEXT NOT NULL,
    next_number INTEGER NOT NULL DEFAULT 1,
    digit_count INTEGER NOT NULL DEFAULT 4,
    is_active INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    FOREIGN KEY (seller_profile_id) REFERENCES seller_profiles(id) ON DELETE CASCADE,
    UNIQUE (seller_profile_id, doc_type, series)
);

CREATE INDEX IF NOT EXISTS idx_seller_active ON seller_profiles(is_active);
CREATE INDEX IF NOT EXISTS idx_clients_archived ON clients(is_archived, name);
CREATE INDEX IF NOT EXISTS idx_tax_profiles_seller ON tax_profiles(seller_profile_id, is_active);
CREATE INDEX IF NOT EXISTS idx_document_series_seller ON document_series(seller_profile_id, is_active);
