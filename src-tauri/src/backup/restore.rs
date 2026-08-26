use crate::backup::archive::create_backup;
use crate::backup::crypto::decrypt_bytes;
use crate::db::connection::{open_connection, run_integrity_check};
use crate::db::migrations::get_current_schema_version;
use crate::domain::contracts::{BackupManifest, RestoreResult};
use crate::error::AppError;
use rusqlite::Connection;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{Cursor, Read};
use std::path::Path;
use zip::ZipArchive;

pub fn restore_backup(
    current_conn: &Connection,
    db_file_path: &Path,
    pdf_dir: &Path,
    backup_file_path: &Path,
    password: &str,
) -> Result<RestoreResult, AppError> {
    if !backup_file_path.exists() {
        return Err(AppError::NotFound("Atsarginės kopijos failas nerastas".into()));
    }

    let mut enc_file = File::open(backup_file_path)?;
    let mut encrypted_bytes = Vec::new();
    enc_file.read_to_end(&mut encrypted_bytes)?;

    // 1. Iššifruojame (jei slaptažodis neteisingas, čia kris saugi klaida)
    let decrypted_zip = decrypt_bytes(&encrypted_bytes, password)?;

    // 2. Išskleidžiame ZIP į laikiną katalogą
    let temp_dir = tempfile::tempdir()?;
    let mut zip = ZipArchive::new(Cursor::new(decrypted_zip))
        .map_err(|e| AppError::Backup(format!("Negalima perskaityti archyvo: {}", e)))?;

    let mut manifest_str = String::new();
    {
        let mut manifest_file = zip
            .by_name("manifest.json")
            .map_err(|_| AppError::Backup("Archyve trūksta manifest.json failo".into()))?;
        manifest_file.read_to_string(&mut manifest_str)?;
    }

    let manifest: BackupManifest = serde_json::from_str(&manifest_str)
        .map_err(|e| AppError::Backup(format!("Pažeistas manifesto formatas: {}", e)))?;

    let current_ver = get_current_schema_version(current_conn)?;
    if manifest.schema_version > current_ver {
        return Err(AppError::Backup(format!(
            "Atsarginė kopija sukurta su naujesne programos versija (schema v{}), dabartinė versija yra v{}",
            manifest.schema_version, current_ver
        )));
    }

    let extracted_db_path = temp_dir.path().join("database.sqlite");
    {
        let mut db_entry = zip
            .by_name("database.sqlite")
            .map_err(|_| AppError::Backup("Archyve trūksta database.sqlite failo".into()))?;
        let mut out_db = File::create(&extracted_db_path)?;
        std::io::copy(&mut db_entry, &mut out_db)?;
    }

    // 3. Tikriname išskleistos DB kontrolinę sumą
    let mut read_db = File::open(&extracted_db_path)?;
    let mut db_bytes = Vec::new();
    read_db.read_to_end(&mut db_bytes)?;

    let mut hasher = Sha256::new();
    hasher.update(&db_bytes);
    let computed_checksum = hex::encode(hasher.finalize());

    if computed_checksum != manifest.db_checksum_sha256 {
        return Err(AppError::Backup(
            "Duomenų bazės kontrolinė suma nesutampa su manifestu! Duomenys pažeisti.".into(),
        ));
    }

    // 4. Tikriname atstatomos DB SQLite vientisumą
    {
        let temp_conn = open_connection(&extracted_db_path)?;
        let integrity_ok = run_integrity_check(&temp_conn)?;
        if !integrity_ok {
            return Err(AppError::Backup(
                "Atstatoma duomenų bazė neperėjo SQLite vientisumo patikros!".into(),
            ));
        }
    }

    // 5. Sukuriame automatinę saugumo pre-restore kopiją dabartinės būsenos
    let pre_restore_dir = db_file_path.parent().unwrap_or(Path::new("."));
    let pre_restore_path = pre_restore_dir.join(format!(
        "pre_restore_backup_{}.ivbackup",
        chrono::Local::now().format("%Y%m%d_%H%M%S")
    ));

    create_backup(current_conn, pdf_dir, &pre_restore_path, password)?;

    // 6. Atstatome duomenų bazę
    std::fs::copy(&extracted_db_path, db_file_path)?;

    // 7. Atstatome PDF failus
    std::fs::create_dir_all(pdf_dir)?;
    for i in 0..zip.len() {
        if let Ok(mut file) = zip.by_index(i) {
            let name = file.name().to_string();
            if name.starts_with("pdfs/") && !name.ends_with('/') {
                let rel_name = name.trim_start_matches("pdfs/");
                let dest_pdf_path = pdf_dir.join(rel_name);
                if let Ok(mut out_f) = File::create(&dest_pdf_path) {
                    let _ = std::io::copy(&mut file, &mut out_f);
                }
            }
        }
    }

    Ok(RestoreResult {
        success: true,
        pre_restore_backup_path: pre_restore_path.to_string_lossy().to_string(),
        restored_invoices: manifest.total_invoices,
        restored_clients: manifest.total_clients,
        restored_sellers: manifest.total_sellers,
    })
}
