-- Migracija 0004: Mokėjimų append-only ledgeris su griežtais trigeriais

CREATE TABLE IF NOT EXISTS payments (
    id TEXT PRIMARY KEY,
    invoice_id TEXT NOT NULL,
    amount_cents INTEGER NOT NULL, -- gali būti teigiamas (mokėjimas) arba neigiamas (reversas)
    payment_date TEXT NOT NULL,
    payment_method TEXT NOT NULL DEFAULT 'bank_transfer', -- 'bank_transfer' | 'cash' | 'card' | 'other'
    reference_number TEXT,
    notes TEXT,
    reversal_of_payment_id TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    FOREIGN KEY (invoice_id) REFERENCES invoices(id),
    FOREIGN KEY (reversal_of_payment_id) REFERENCES payments(id)
);

CREATE INDEX IF NOT EXISTS idx_payments_invoice ON payments(invoice_id, payment_date);
CREATE INDEX IF NOT EXISTS idx_payments_reversal ON payments(reversal_of_payment_id);

CREATE TRIGGER IF NOT EXISTS trg_prevent_update_payment
BEFORE UPDATE ON payments
FOR EACH ROW
BEGIN
    SELECT RAISE(ABORT, 'Mokėjimų redagavimas draudžiamas. Atlikite atvirkštinį įrašą.');
END;

CREATE TRIGGER IF NOT EXISTS trg_prevent_delete_payment
BEFORE DELETE ON payments
FOR EACH ROW
BEGIN
    SELECT RAISE(ABORT, 'Mokėjimų trynimas draudžiamas. Atlikite atvirkštinį įrašą.');
END;
