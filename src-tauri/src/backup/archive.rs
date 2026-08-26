use crate::backup::crypto::encrypt_bytes;
use crate::db::migrations::get_current_schema_version;
use crate::domain::contracts::{BackupManifest, BackupResult};
use crate::domain::invoice::GENERATOR_VERSION;
use crate::error::AppError;
use rusqlite::Connection;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{Cursor, Read, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

pub fn create_backup(
    conn: &Connection,
    pdf_dir: &Path,
    target_backup_path: &Path,
    password: &str,
) -> Result<BackupResult, AppError> {
    if password.trim().is_empty() {
        return Err(AppError::Validation(
            "Atsarginės kopijos slaptažodis negali būti tuščias".into(),
        ));
    }

    let temp_dir = tempfile::tempdir()?;
    let temp_db_path = temp_dir.path().join("backup_db.sqlite");

    // Saugus SQLite kopijavimas naudojant rusqlite Backup API (veikia su WAL)
    {
        let mut dst_conn = Connection::open(&temp_db_path)?;
        let backup = rusqlite::backup::Backup::new(conn, &mut dst_conn)?;
        backup
            .run_to_completion(100, std::time::Duration::from_millis(50), None)
            .map_err(|e| AppError::Backup(format!("SQLite backup klaida: {}", e)))?;
    }

    let mut db_file = File::open(&temp_db_path)?;
    let mut db_bytes = Vec::new();
    db_file.read_to_end(&mut db_bytes)?;

    let mut hasher = Sha256::new();
    hasher.update(&db_bytes);
    let db_checksum = hex::encode(hasher.finalize());

    let schema_ver = get_current_schema_version(conn)?;

    let total_invoices: i64 = conn
        .query_row("SELECT COUNT(*) FROM invoices", [], |r| r.get(0))
        .unwrap_or(0);
    let total_sellers: i64 = conn
        .query_row("SELECT COUNT(*) FROM seller_profiles", [], |r| r.get(0))
        .unwrap_or(0);
    let total_clients: i64 = conn
        .query_row("SELECT COUNT(*) FROM clients", [], |r| r.get(0))
        .unwrap_or(0);

    let manifest = BackupManifest {
        app_version: "1.0.0".to_string(),
        schema_version: schema_ver,
        generator_version: GENERATOR_VERSION.to_string(),
        created_at: chrono::Local::now().to_rfc3339(),
        db_checksum_sha256: db_checksum,
        total_invoices,
        total_sellers,
        total_clients,
        files: vec!["database.sqlite".to_string()],
    };

    let manifest_json = serde_json::to_string_pretty(&manifest)?;

    // Kuriame ZIP archyvą atmintyje
    let mut zip_buffer = Cursor::new(Vec::new());
    {
        let mut zip = ZipWriter::new(&mut zip_buffer);
        let options = SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);

        zip.start_file("manifest.json", options)
            .map_err(|e| AppError::Backup(format!("ZIP klaida: {}", e)))?;
        zip.write_all(manifest_json.as_bytes())?;

        zip.start_file("database.sqlite", options)
            .map_err(|e| AppError::Backup(format!("ZIP klaida: {}", e)))?;
        zip.write_all(&db_bytes)?;

        // Pridedame PDF failus, jei yra
        if pdf_dir.exists() {
            if let Ok(entries) = std::fs::read_dir(pdf_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_file() {
                        if let Some(fname) = path.file_name().and_then(|n| n.to_str()) {
                            let zip_entry_name = format!("pdfs/{}", fname);
                            if let Ok(mut pf) = File::open(&path) {
                                let mut pbytes = Vec::new();
                                if pf.read_to_end(&mut pbytes).is_ok() {
                                    let _ = zip.start_file(zip_entry_name, options);
                                    let _ = zip.write_all(&pbytes);
                                }
                            }
                        }
                    }
                }
            }
        }

        zip.finish()
            .map_err(|e| AppError::Backup(format!("ZIP užbaigimo klaida: {}", e)))?;
    }

    let unencrypted_zip = zip_buffer.into_inner();

    // Užšifruojame
    let encrypted_payload = encrypt_bytes(&unencrypted_zip, password)?;

    if let Some(parent) = target_backup_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut out_file = File::create(target_backup_path)?;
    out_file.write_all(&encrypted_payload)?;

    let mut out_hasher = Sha256::new();
    out_hasher.update(&encrypted_payload);
    let out_checksum = hex::encode(out_hasher.finalize());

    Ok(BackupResult {
        backup_path: target_backup_path.to_string_lossy().to_string(),
        file_size_bytes: encrypted_payload.len() as u64,
        checksum_sha256: out_checksum,
        created_at: manifest.created_at,
    })
}
