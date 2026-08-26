-- Migracija 0005: Pataisyti išrašytų sąskaitų ir eilučių nekintamumo trigeriai

DROP TRIGGER IF EXISTS trg_prevent_update_issued_invoice;

CREATE TRIGGER trg_prevent_update_issued_invoice
BEFORE UPDATE ON invoices
FOR EACH ROW
WHEN OLD.status = 'issued'
BEGIN
    SELECT RAISE(ABORT, 'Išrašytos sąskaitos modifikuoti negalima.');
END;

DROP TRIGGER IF EXISTS trg_prevent_delete_issued_invoice;

CREATE TRIGGER trg_prevent_delete_issued_invoice
BEFORE DELETE ON invoices
FOR EACH ROW
WHEN OLD.status = 'issued'
BEGIN
    SELECT RAISE(ABORT, 'Išrašytos sąskaitos trinti negalima.');
END;

DROP TRIGGER IF EXISTS trg_prevent_update_issued_invoice_items;

CREATE TRIGGER trg_prevent_update_issued_invoice_items
BEFORE UPDATE ON invoice_items
FOR EACH ROW
WHEN (SELECT status FROM invoices WHERE id = OLD.invoice_id) = 'issued'
BEGIN
    SELECT RAISE(ABORT, 'Išrašytos sąskaitos eilučių modifikuoti negalima.');
END;

DROP TRIGGER IF EXISTS trg_prevent_delete_issued_invoice_items;

CREATE TRIGGER trg_prevent_delete_issued_invoice_items
BEFORE DELETE ON invoice_items
FOR EACH ROW
WHEN (SELECT status FROM invoices WHERE id = OLD.invoice_id) = 'issued'
BEGIN
    SELECT RAISE(ABORT, 'Išrašytos sąskaitos eilučių trinti negalima.');
END;
