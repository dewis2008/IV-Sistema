-- Migracija 0006: PVM (VAT) pašalinimas iš schemos

-- 1. Pašaliname mokesčių profilių lentelę ir indeksus
DROP INDEX IF EXISTS idx_tax_profiles_seller;
DROP TABLE IF EXISTS tax_profiles;

-- 2. Pašaliname PVM laukus iš pardavėjų lentelės
ALTER TABLE seller_profiles DROP COLUMN vat_code;
ALTER TABLE seller_profiles DROP COLUMN is_vat_payer;

-- 3. Pašaliname PVM lauką iš klientų lentelės
ALTER TABLE clients DROP COLUMN vat_code;

-- 4. Pašaliname PVM laukus iš sąskaitų faktūrų lentelės
ALTER TABLE invoices DROP COLUMN tax_cents;
ALTER TABLE invoices DROP COLUMN tax_snapshot_json;

-- 5. Pašaliname PVM laukus iš sąskaitų faktūrų eilučių lentelės
ALTER TABLE invoice_items DROP COLUMN tax_rate_basis_points;
ALTER TABLE invoice_items DROP COLUMN tax_cents;
ALTER TABLE invoice_items DROP COLUMN tax_profile_id;
