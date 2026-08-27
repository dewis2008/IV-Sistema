-- Pardavėjo individualios veiklos mokesčių nustatymai.
ALTER TABLE seller_profiles
    ADD COLUMN minimum_psd_months INTEGER NOT NULL DEFAULT 0
    CHECK (minimum_psd_months BETWEEN 0 AND 12);

ALTER TABLE seller_profiles
    ADD COLUMN pension_accumulation_3_percent INTEGER NOT NULL DEFAULT 0
    CHECK (pension_accumulation_3_percent IN (0, 1));

ALTER TABLE seller_profiles
    ADD COLUMN vsd_exempt INTEGER NOT NULL DEFAULT 0
    CHECK (vsd_exempt IN (0, 1));

-- Išlaikome ankstesnę Dashboard numatytąją logiką jau esantiems profiliams.
UPDATE seller_profiles
SET minimum_psd_months = CASE WHEN is_health_insured = 1 THEN 0 ELSE 12 END;
