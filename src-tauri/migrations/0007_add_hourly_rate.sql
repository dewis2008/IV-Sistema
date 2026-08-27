-- Migracija 0007: Pridėti numatytąjį valandinį įkainį prie pardavėjo profilio

ALTER TABLE seller_profiles ADD COLUMN default_hourly_rate_cents INTEGER;
