-- Migracija 0012: Serijų numeravimo laukų apribojimai
CREATE TABLE document_series_new (
    id TEXT PRIMARY KEY,
    seller_profile_id TEXT NOT NULL,
    doc_type TEXT NOT NULL DEFAULT 'invoice' CHECK (doc_type IN ('invoice', 'credit_note')),
    series TEXT NOT NULL,
    next_number INTEGER NOT NULL DEFAULT 1 CHECK (
        typeof(next_number) = 'integer'
        AND next_number BETWEEN 1 AND 9223372036854775806
    ),
    digit_count INTEGER NOT NULL DEFAULT 4 CHECK (
        typeof(digit_count) = 'integer'
        AND digit_count BETWEEN 1 AND 10
    ),
    is_active INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    FOREIGN KEY (seller_profile_id) REFERENCES seller_profiles(id) ON DELETE CASCADE,
    UNIQUE (seller_profile_id, doc_type, series)
);

INSERT INTO document_series_new (
    id, seller_profile_id, doc_type, series, next_number, digit_count, is_active, created_at
)
SELECT id, seller_profile_id, doc_type, series, next_number, digit_count, is_active, created_at
FROM document_series;

DROP TABLE document_series;
ALTER TABLE document_series_new RENAME TO document_series;
CREATE INDEX idx_document_series_seller ON document_series(seller_profile_id, is_active);
