-- Išrašytas sąskaitas galima ištrinti kartu su jų priklausomais įrašais.
DROP TRIGGER IF EXISTS trg_prevent_delete_issued_invoice;
DROP TRIGGER IF EXISTS trg_prevent_delete_issued_invoice_items;
DROP TRIGGER IF EXISTS trg_prevent_delete_payment;
