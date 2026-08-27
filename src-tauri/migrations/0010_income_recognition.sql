-- Migracija 0010: Pajamų pripažinimo principas individualios veiklos mokesčiams

ALTER TABLE seller_profiles
    ADD COLUMN income_recognition TEXT NOT NULL DEFAULT 'cash'
    CHECK (income_recognition IN ('cash', 'accrual'));
