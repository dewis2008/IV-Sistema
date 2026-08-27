-- Migracija 0009: Neleidžiame pridėti eilučių prie jau išrašytos sąskaitos

DROP TRIGGER IF EXISTS trg_prevent_insert_issued_invoice_items;

CREATE TRIGGER trg_prevent_insert_issued_invoice_items
BEFORE INSERT ON invoice_items
FOR EACH ROW
WHEN (SELECT status FROM invoices WHERE id = NEW.invoice_id) = 'issued'
BEGIN
    SELECT RAISE(ABORT, 'Išrašytos sąskaitos eilučių pridėti negalima.');
END;

DROP TRIGGER IF EXISTS trg_prevent_update_issued_invoice_items;

CREATE TRIGGER trg_prevent_update_issued_invoice_items
BEFORE UPDATE ON invoice_items
FOR EACH ROW
WHEN EXISTS (
    SELECT 1 FROM invoices
    WHERE id IN (OLD.invoice_id, NEW.invoice_id) AND status = 'issued'
)
BEGIN
    SELECT RAISE(ABORT, 'Išrašytos sąskaitos eilučių modifikuoti negalima.');
END;
