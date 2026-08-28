use crate::error::AppError;
use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};

const INVOICES_V3_CANONICAL_CHECKSUM: &str =
    "b1e78538d117fede9c051ce7c62c992050ce3ba0bbd0e68c5eb916dbabe9a0f6";
const INVOICES_V3_COMPAT_CHECKSUM: &str =
    "7519a576c35b3774cb0a63d68e9cd75a12ff6a806397f463e6a8623026a27d67";

pub struct Migration {
    pub version: i64,
    pub name: &'static str,
    pub sql: &'static str,
}

pub const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        name: "0001_initial",
        sql: include_str!("../../migrations/0001_initial.sql"),
    },
    Migration {
        version: 2,
        name: "0002_profiles",
        sql: include_str!("../../migrations/0002_profiles.sql"),
    },
    Migration {
        version: 3,
        name: "0003_invoices",
        sql: include_str!("../../migrations/0003_invoices.sql"),
    },
    Migration {
        version: 4,
        name: "0004_payments_credit",
        sql: include_str!("../../migrations/0004_payments_credit.sql"),
    },
    Migration {
        version: 5,
        name: "0005_fix_issued_triggers",
        sql: include_str!("../../migrations/0005_fix_issued_triggers.sql"),
    },
    Migration {
        version: 6,
        name: "0006_remove_vat",
        sql: include_str!("../../migrations/0006_remove_vat.sql"),
    },
    Migration {
        version: 7,
        name: "0007_add_hourly_rate",
        sql: include_str!("../../migrations/0007_add_hourly_rate.sql"),
    },
    Migration {
        version: 8,
        name: "0008_health_insurance",
        sql: include_str!("../../migrations/0008_health_insurance.sql"),
    },
    Migration {
        version: 9,
        name: "0009_harden_issued_invoice_immutability",
        sql: include_str!("../../migrations/0009_harden_issued_invoice_immutability.sql"),
    },
    Migration {
        version: 10,
        name: "0010_income_recognition",
        sql: include_str!("../../migrations/0010_income_recognition.sql"),
    },
    Migration {
        version: 11,
        name: "0011_tax_profile",
        sql: include_str!("../../migrations/0011_tax_profile.sql"),
    },
    Migration {
        version: 12,
        name: "0012_harden_document_series",
        sql: include_str!("../../migrations/0012_harden_document_series.sql"),
    },
    Migration {
        version: 13,
        name: "0013_allow_invoice_deletion",
        sql: include_str!("../../migrations/0013_allow_invoice_deletion.sql"),
    },
];

fn compute_checksum(sql: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(sql.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn run_migrations(conn: &mut Connection) -> Result<(), AppError> {
    // Užtikriname, kad schema_migrations lentelė egzistuoja
    conn.execute(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            checksum TEXT NOT NULL,
            applied_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
        )",
        [],
    )?;

    for migration in MIGRATIONS {
        let checksum = compute_checksum(migration.sql);

        let existing: Option<(String,)> = conn
            .query_row(
                "SELECT checksum FROM schema_migrations WHERE version = ?1",
                params![migration.version],
                |row| Ok((row.get(0)?,)),
            )
            .ok();

        if let Some((stored_checksum,)) = existing {
            let is_known_v3_variant =
                migration.version == 3
                    && checksum == INVOICES_V3_CANONICAL_CHECKSUM
                    && stored_checksum == INVOICES_V3_COMPAT_CHECKSUM;
            if stored_checksum != checksum && !is_known_v3_variant {
                return Err(AppError::Conflict(format!(
                    "Migracijos {} kontrolinė suma nesutampa su pritaikyta versija! Išsaugota: {}, Nauja: {}",
                    migration.name, stored_checksum, checksum
                )));
            }
            continue;
        }

        // 0012 perkuria FK nurodomą lentelę, todėl FK tik šios migracijos metu išjungiami.
        let disables_foreign_keys = migration.version == 12;
        if disables_foreign_keys {
            conn.execute_batch("PRAGMA foreign_keys = OFF")?;
        }

        let result: Result<(), AppError> = (|| {
            // Vykdome migraciją atominėje transakcijoje
            let tx = conn.transaction()?;
            tx.execute_batch(migration.sql)?;
            tx.execute(
                "INSERT INTO schema_migrations (version, name, checksum) VALUES (?1, ?2, ?3)",
                params![migration.version, migration.name, checksum],
            )?;
            tx.commit()?;
            Ok(())
        })();

        if disables_foreign_keys {
            conn.execute_batch("PRAGMA foreign_keys = ON")?;
        }
        result?;
    }

    Ok(())
}

pub fn get_current_schema_version(conn: &Connection) -> Result<i64, AppError> {
    let version: Option<i64> = conn
        .query_row(
            "SELECT MAX(version) FROM schema_migrations",
            [],
            |row| row.get(0),
        )
        .ok()
        .flatten();

    Ok(version.unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::connection::open_in_memory;

    #[test]
    fn test_migrations_run_successfully() {
        let mut conn = open_in_memory().unwrap();
        run_migrations(&mut conn).unwrap();

        let ver = get_current_schema_version(&conn).unwrap();
        assert_eq!(ver, 13);

        // Pakartotinis paleidimas yra idempotentinis
        assert!(run_migrations(&mut conn).is_ok());
    }

    #[test]
    fn test_document_series_constraints_reject_invalid_values() {
        let mut conn = open_in_memory().unwrap();
        run_migrations(&mut conn).unwrap();
        conn.execute(
            "INSERT INTO seller_profiles (id, name, code, address, email, phone, iban, bank_name)
             VALUES ('seller-1', 'Pardavėjas', '123456789', 'Adresas 1', 'seller@test.lt', '+37060000000', 'LT123', 'Bankas')",
            [],
        )
        .unwrap();

        for (id, doc_type, next_number, digit_count) in [
            ("bad-number", "invoice", -10, 4),
            ("bad-digits", "invoice", 1, 11),
            ("bad-type", "other", 1, 4),
        ] {
            assert!(conn
                .execute(
                    "INSERT INTO document_series (id, seller_profile_id, doc_type, series, next_number, digit_count)
                     VALUES (?1, 'seller-1', ?2, ?1, ?3, ?4)",
                    params![id, doc_type, next_number, digit_count],
                )
                .is_err());
        }
    }

    #[test]
    fn test_known_v3_checksum_variant_is_accepted() {
        let mut conn = open_in_memory().unwrap();
        run_migrations(&mut conn).unwrap();
        assert_eq!(
            compute_checksum(MIGRATIONS[2].sql),
            INVOICES_V3_CANONICAL_CHECKSUM
        );
        conn.execute(
            "UPDATE schema_migrations SET checksum = ?1 WHERE version = 3",
            [INVOICES_V3_COMPAT_CHECKSUM],
        )
        .unwrap();

        assert!(run_migrations(&mut conn).is_ok());
    }

    #[test]
    fn test_issued_invoice_immutability_triggers() {
        let mut conn = open_in_memory().unwrap();
        run_migrations(&mut conn).unwrap();

        // Sukuriame pardavėją ir pirkėją
        conn.execute(
            "INSERT INTO seller_profiles (id, name, code, address, email, phone, iban, bank_name, is_active)
             VALUES ('seller-1', 'Pardavėjas', '123456789', 'Adresas 1', 'seller@test.lt', '+37060000000', 'LT123', 'Bankas', 1)",
            [],
        ).unwrap();

        conn.execute(
            "INSERT INTO clients (id, client_type, name, address, is_archived)
             VALUES ('client-1', 'company', 'Klientas', 'Adresas 2', 0)",
            [],
        ).unwrap();

        // 1. Juodraštis - leidžia modifikuoti ir trinti
        conn.execute(
            "INSERT INTO invoices (id, seller_profile_id, client_id, kind, status, issue_date, service_date, due_date)
             VALUES ('inv-draft', 'seller-1', 'client-1', 'invoice', 'draft', '2026-08-26', '2026-08-26', '2026-09-09')",
            [],
        ).unwrap();

        conn.execute(
            "INSERT INTO invoice_items (id, invoice_id, position, description, quantity_micros, unit_price_cents)
             VALUES ('item-draft', 'inv-draft', 1, 'Prekė', 1000000, 1000)",
            [],
        ).unwrap();

        // Modifikuojame juodraštį
        assert!(conn.execute("UPDATE invoices SET notes = 'Pakeista' WHERE id = 'inv-draft'", []).is_ok());
        assert!(conn.execute("UPDATE invoice_items SET description = 'Pakeista prekė' WHERE id = 'item-draft'", []).is_ok());

        // 2. Išrašyta sąskaita
        conn.execute(
            "INSERT INTO invoices (id, seller_profile_id, client_id, kind, status, issue_date, service_date, due_date)
             VALUES ('inv-issued', 'seller-1', 'client-1', 'invoice', 'draft', '2026-08-26', '2026-08-26', '2026-09-09')",
            [],
        ).unwrap();

        conn.execute(
            "INSERT INTO invoice_items (id, invoice_id, position, description, quantity_micros, unit_price_cents)
             VALUES ('item-issued', 'inv-issued', 1, 'Paslauga', 1000000, 5000)",
            [],
        ).unwrap();

        conn.execute("UPDATE invoices SET status = 'issued' WHERE id = 'inv-issued'", [])
            .unwrap();

        // Trigeris 1: draudžia atnaujinti bet kurį lauką išrašytoje sąskaitoje
        let res_upd_notes = conn.execute("UPDATE invoices SET notes = 'Bandymas' WHERE id = 'inv-issued'", []);
        assert!(res_upd_notes.is_err(), "Turėjo užblokuoti notes atnaujinimą išrašytai sąskaitai");

        // Trigeris 1: draudžia pakeisti statusą atgal į draft
        let res_upd_status = conn.execute("UPDATE invoices SET status = 'draft' WHERE id = 'inv-issued'", []);
        assert!(res_upd_status.is_err(), "Turėjo užblokuoti status pakeitimą į draft");

        // Išrašytą sąskaitą galima ištrinti kartu su jos eilutėmis.
        let res_del_inv = conn.execute("DELETE FROM invoices WHERE id = 'inv-issued'", []);
        assert!(res_del_inv.is_ok(), "Išrašytą sąskaitą turi būti galima ištrinti");

        // Toliau tikriname nekintamumą su antra išrašyta sąskaita.
        conn.execute(
            "INSERT INTO invoices (id, seller_profile_id, client_id, kind, status, issue_date, service_date, due_date)
             VALUES ('inv-issued-2', 'seller-1', 'client-1', 'invoice', 'draft', '2026-08-26', '2026-08-26', '2026-09-09')",
            [],
        ).unwrap();
        conn.execute(
            "INSERT INTO invoice_items (id, invoice_id, position, description, quantity_micros, unit_price_cents)
             VALUES ('item-issued-2', 'inv-issued-2', 1, 'Paslauga', 1000000, 5000)",
            [],
        ).unwrap();
        conn.execute("UPDATE invoices SET status = 'issued' WHERE id = 'inv-issued-2'", []).unwrap();

        // Trigeris 3: draudžia atnaujinti išrašytos sąskaitos eilutes
        let res_upd_item = conn.execute("UPDATE invoice_items SET description = 'Bandymas' WHERE id = 'item-issued-2'", []);
        assert!(res_upd_item.is_err(), "Turėjo užblokuoti išrašytos sąskaitos eilutės atnaujinimą");

        // Eilutės ištrynimas leidžiamas, kad būtų galima ištrinti visą sąskaitą.
        let res_del_item = conn.execute("DELETE FROM invoice_items WHERE id = 'item-issued-2'", []);
        assert!(res_del_item.is_ok(), "Išrašytos sąskaitos eilutę turi būti galima ištrinti");

        // Trigeris 5: draudžia pridėti eilutę prie išrašytos sąskaitos
        let res_ins_item = conn.execute(
            "INSERT INTO invoice_items (id, invoice_id, position, description, quantity_micros, unit_price_cents)
             VALUES ('item-forbidden', 'inv-issued-2', 2, 'Bandymas', 1000000, 1000)",
            [],
        );
        assert!(res_ins_item.is_err(), "Turėjo užblokuoti eilutės pridėjimą prie išrašytos sąskaitos");

        let res_move_item = conn.execute(
            "UPDATE invoice_items SET invoice_id = 'inv-issued-2' WHERE id = 'item-draft'",
            [],
        );
        assert!(res_move_item.is_err(), "Turėjo užblokuoti juodraščio eilutės perkėlimą į išrašytą sąskaitą");

        // Trinant pirminę sąskaitą pašalinamos ir susijusios kreditinės sąskaitos bei mokėjimai.
        conn.execute(
            "INSERT INTO invoices (id, seller_profile_id, client_id, kind, status, issue_date, service_date, due_date)
             VALUES ('inv-to-delete', 'seller-1', 'client-1', 'invoice', 'issued', '2026-08-26', '2026-08-26', '2026-09-09')",
            [],
        ).unwrap();
        conn.execute(
            "INSERT INTO invoices (id, seller_profile_id, client_id, kind, status, issue_date, service_date, due_date, original_invoice_id)
             VALUES ('credit-to-delete', 'seller-1', 'client-1', 'credit_note', 'issued', '2026-08-26', '2026-08-26', '2026-09-09', 'inv-to-delete')",
            [],
        ).unwrap();
        conn.execute(
            "INSERT INTO payments (id, invoice_id, amount_cents, payment_date, payment_method)
             VALUES ('payment-to-delete', 'inv-to-delete', 1000, '2026-08-26', 'bank_transfer')",
            [],
        ).unwrap();

        crate::db::repositories::invoice_repo::delete_invoice(&mut conn, "inv-to-delete").unwrap();
        assert_eq!(conn.query_row("SELECT COUNT(*) FROM invoices WHERE id IN ('inv-to-delete', 'credit-to-delete')", [], |row| row.get::<_, i64>(0)).unwrap(), 0);
        assert_eq!(conn.query_row("SELECT COUNT(*) FROM payments WHERE id = 'payment-to-delete'", [], |row| row.get::<_, i64>(0)).unwrap(), 0);
    }
}
