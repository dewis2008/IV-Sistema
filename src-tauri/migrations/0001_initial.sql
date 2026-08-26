-- Migracija 0001: Pradinė schemos kontrolė ir nustatymai

CREATE TABLE IF NOT EXISTS schema_migrations (
    version INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    checksum TEXT NOT NULL,
    applied_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

CREATE TABLE IF NOT EXISTS app_settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

INSERT OR IGNORE INTO app_settings (key, value) VALUES ('active_seller_id', '');
INSERT OR IGNORE INTO app_settings (key, value) VALUES ('theme', 'system');
INSERT OR IGNORE INTO app_settings (key, value) VALUES ('default_due_days', '14');
