-- Migracija 0003: Sąskaitų faktūrų, eilučių, įvykių ir sugeneruotų dokumentų lentelės su nekintamumo trigeriais

CREATE TABLE IF NOT EXISTS invoices (
    id TEXT PRIMARY KEY,
    seller_profile_id TEXT NOT NULL,
    client_id TEXT NOT NULL,
    series_id TEXT,
    kind TEXT NOT NULL DEFAULT 'invoice', -- 'invoice' | 'credit_note'
    status TEXT NOT NULL DEFAULT 'draft', -- 'draft' | 'issued'
    series TEXT,
    number INTEGER,
    full_number TEXT,
    issue_date TEXT NOT NULL,
    service_date TEXT NOT NULL,
    due_date TEXT NOT NULL,
    subtotal_cents INTEGER NOT NULL DEFAULT 0,
    tax_cents INTEGER NOT NULL DEFAULT 0,
    total_cents INTEGER NOT NULL DEFAULT 0,
    notes TEXT,
    payment_terms TEXT,
    currency TEXT NOT NULL DEFAULT 'EUR',
    original_invoice_id TEXT,
    seller_snapshot_json TEXT,
    client_snapshot_json TEXT,
    tax_snapshot_json TEXT,
    canonical_hash TEXT,
    generator_version TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    issued_at TEXT,
    FOREIGN KEY (seller_profile_id) REFERENCES seller_profiles(id),
    FOREIGN KEY (client_id) REFERENCES clients(id),
    FOREIGN KEY (series_id) REFERENCES document_series(id),
    FOREIGN KEY (original_invoice_id) REFERENCES invoices(id)
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_invoices_unique_issued_number
ON invoices(seller_profile_id, series, number)
WHERE status = 'issued';

CREATE INDEX IF NOT EXISTS idx_invoices_status_date ON invoices(status, issue_date);
CREATE INDEX IF NOT EXISTS idx_invoices_due_date ON invoices(due_date);
CREATE INDEX IF NOT EXISTS idx_invoices_client ON invoices(client_id, issue_date);
CREATE INDEX IF NOT EXISTS idx_invoices_original ON invoices(original_invoice_id);

CREATE TABLE IF NOT EXISTS invoice_items (
    id TEXT PRIMARY KEY,
    invoice_id TEXT NOT NULL,
    position INTEGER NOT NULL DEFAULT 1,
    description TEXT NOT NULL,
    unit TEXT NOT NULL DEFAULT 'vnt.',
    quantity_micros INTEGER NOT NULL DEFAULT 1000000,
    unit_price_cents INTEGER NOT NULL DEFAULT 0,
    tax_rate_basis_points INTEGER NOT NULL DEFAULT 0,
    subtotal_cents INTEGER NOT NULL DEFAULT 0,
    tax_cents INTEGER NOT NULL DEFAULT 0,
    total_cents INTEGER NOT NULL DEFAULT 0,
    tax_profile_id TEXT,
    FOREIGN KEY (invoice_id) REFERENCES invoices(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_invoice_items_invoice ON invoice_items(invoice_id, position);

CREATE TABLE IF NOT EXISTS invoice_events (
    id TEXT PRIMARY KEY,
    invoice_id TEXT NOT NULL,
    event_type TEXT NOT NULL, -- 'draft_created' | 'draft_updated' | 'issued' | 'credit_issued' | 'payment_recorded' | 'payment_reversed' | 'pdf_generated'
    payload_json TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    FOREIGN KEY (invoice_id) REFERENCES invoices(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_invoice_events_invoice ON invoice_events(invoice_id, created_at);

CREATE TABLE IF NOT EXISTS generated_documents (
    id TEXT PRIMARY KEY,
    invoice_id TEXT NOT NULL,
    file_path TEXT NOT NULL,
    canonical_hash TEXT NOT NULL,
    pdf_sha256 TEXT NOT NULL,
    generator_version TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    FOREIGN KEY (invoice_id) REFERENCES invoices(id) ON DELETE CASCADE
);

-- Trigeriai: apsaugo išrašytas sąskaitas ir jų eilutes nuo modifikavimo ar trynimo

CREATE TRIGGER IF NOT EXISTS trg_prevent_update_issued_invoice
BEFORE UPDATE ON invoices
FOR EACH ROW
WHEN OLD.status = 'issued' AND NEW.status = 'issued'
BEGIN
    SELECT RAISE(ABORT, 'Išrašytos sąskaitos modifikuoti negalima.');
END;

CREATE TRIGGER IF NOT EXISTS trg_prevent_delete_issued_invoice
BEFORE DELETE ON invoices
FOR EACH ROW
WHEN OLD.status = 'issued'
BEGIN
    SELECT RAISE(ABORT, 'Išrašytos sąskaitos trinti negalima.');
END;

CREATE TRIGGER IF NOT EXISTS trg_prevent_update_issued_invoice_items
BEFORE UPDATE ON invoice_items
FOR EACH ROW
WHEN (SELECT status FROM invoices WHERE id = OLD.invoice_id) = 'issued'
BEGIN
    SELECT RAISE(ABORT, 'Išrašytos sąskaitos eilučių modifikuoti negalima.');
END;

CREATE TRIGGER IF NOT EXISTS trg_prevent_delete_issued_invoice_items
BEFORE DELETE ON invoice_items
FOR EACH ROW
WHEN (SELECT status FROM invoices WHERE id = OLD.invoice_id) = 'issued'
BEGIN
    SELECT RAISE(ABORT, 'Išrašytos sąskaitos eilučių trinti negalima.');
END;
