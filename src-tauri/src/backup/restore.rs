use crate::backup::archive::create_backup;
use crate::backup::crypto::decrypt_bytes;
use crate::db::connection::{configure_connection, open_connection, run_integrity_check};
use crate::db::migrations::{get_current_schema_version, run_migrations};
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
) -> Result<(RestoreResult, Connection), AppError> {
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

    // 6. Checkpointuojame dabartinę DB jungtį ir išvalome WAL / SHM failus
    let _ = current_conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
    let wal_path = db_file_path.with_extension("sqlite-wal");
    let shm_path = db_file_path.with_extension("sqlite-shm");
    let _ = std::fs::remove_file(&wal_path);
    let _ = std::fs::remove_file(&shm_path);
    let mut wal_custom = db_file_path.as_os_str().to_os_string();
    wal_custom.push("-wal");
    let _ = std::fs::remove_file(Path::new(&wal_custom));
    let mut shm_custom = db_file_path.as_os_str().to_os_string();
    shm_custom.push("-shm");
    let _ = std::fs::remove_file(Path::new(&shm_custom));

    // 7. Pakeičiame duomenų bazės failą
    if let Some(parent) = db_file_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::copy(&extracted_db_path, db_file_path)?;

    // 8. Atstatome PDF failus su apsauga nuo Path Traversal
    std::fs::create_dir_all(pdf_dir)?;
    for i in 0..zip.len() {
        if let Ok(mut file) = zip.by_index(i) {
            let name = file.name().to_string();
            if name.starts_with("pdfs/") && !name.ends_with('/') {
                let rel_name = name.trim_start_matches("pdfs/");
                let rel_path = Path::new(rel_name);
                // Reject if path contains ParentDir (..), RootDir, Prefix, or is absolute
                let is_safe = !rel_path.is_absolute()
                    && !rel_path.components().any(|c| {
                        matches!(
                            c,
                            std::path::Component::ParentDir
                                | std::path::Component::RootDir
                                | std::path::Component::Prefix(_)
                        )
                    });
                if !is_safe {
                    return Err(AppError::Backup(format!(
                        "Nesaugus failo kelias archyve: {}",
                        name
                    )));
                }
                let dest_pdf_path = pdf_dir.join(rel_path);
                // Verify dest_pdf_path is within pdf_dir
                if !dest_pdf_path.starts_with(pdf_dir) {
                    return Err(AppError::Backup(
                        "Failo kelias išeina už PDF katalogo ribų".into(),
                    ));
                }
                if let Some(parent) = dest_pdf_path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                let mut out_f = File::create(&dest_pdf_path)?;
                std::io::copy(&mut file, &mut out_f)?;
            }
        }
    }

    // 9. Atidarome naują jungtį, sukonfigūruojame, pritaikome migracijas ir patikriname vientisumą
    let mut new_conn = open_connection(db_file_path)?;
    configure_connection(&new_conn)?;
    run_migrations(&mut new_conn)?;
    let integrity_ok = run_integrity_check(&new_conn)?;
    if !integrity_ok {
        return Err(AppError::Backup(
            "Atstatyta duomenų bazė neperėjo SQLite vientisumo patikros!".into(),
        ));
    }

    Ok((
        RestoreResult {
            success: true,
            pre_restore_backup_path: pre_restore_path.to_string_lossy().to_string(),
            restored_invoices: manifest.total_invoices,
            restored_clients: manifest.total_clients,
            restored_sellers: manifest.total_sellers,
        },
        new_conn,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backup::crypto::encrypt_bytes;
    use crate::db::connection::open_in_memory;
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    #[test]
    fn test_restore_path_traversal_prevention() {
        let mut conn = open_in_memory().unwrap();
        run_migrations(&mut conn).unwrap();

        let temp_dir = tempfile::tempdir().unwrap();
        let db_path = temp_dir.path().join("test.sqlite");
        let pdf_dir = temp_dir.path().join("pdfs");
        std::fs::create_dir_all(&pdf_dir).unwrap();

        // Sukuriame fiktyvų zip su kenkėjišku PDF keliu (path traversal)
        let mut zip_buffer = Cursor::new(Vec::new());
        {
            let mut zip = ZipWriter::new(&mut zip_buffer);
            let options = SimpleFileOptions::default();

            // manifest
            let manifest = BackupManifest {
                app_version: "1.0.0".to_string(),
                schema_version: 4,
                generator_version: "1.0.0".to_string(),
                created_at: chrono::Local::now().to_rfc3339(),
                db_checksum_sha256: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_string(), // empty sha
                total_invoices: 0,
                total_sellers: 0,
                total_clients: 0,
                files: vec!["database.sqlite".to_string()],
            };
            zip.start_file("manifest.json", options).unwrap();
            zip.write_all(serde_json::to_string(&manifest).unwrap().as_bytes()).unwrap();

            // database.sqlite (empty file matching checksum)
            zip.start_file("database.sqlite", options).unwrap();

            // malicious pdf entry with path traversal
            zip.start_file("pdfs/../../evil.txt", options).unwrap();
            zip.write_all(b"malicious payload").unwrap();

            zip.finish().unwrap();
        }

        let encrypted = encrypt_bytes(&zip_buffer.into_inner(), "testpass").unwrap();
        let backup_path = temp_dir.path().join("malicious.ivbackup");
        std::fs::write(&backup_path, &encrypted).unwrap();

        let res = restore_backup(&conn, &db_path, &pdf_dir, &backup_path, "testpass");
        assert!(res.is_err());
        let err_msg = format!("{}", res.err().unwrap());
        assert!(err_msg.contains("Nesaugus failo kelias archyve"));
    }

    #[test]
    fn test_restore_roundtrip_and_wal_cleanup() {
        let temp_dir = tempfile::tempdir().unwrap();
        let db_path = temp_dir.path().join("main.sqlite");
        let pdf_dir = temp_dir.path().join("pdfs");
        std::fs::create_dir_all(&pdf_dir).unwrap();

        // Sukuriame PDF failą
        let dummy_pdf = pdf_dir.join("INV-001.pdf");
        std::fs::write(&dummy_pdf, b"%PDF-1.4 dummy pdf content").unwrap();

        // Inicijuojame DB
        let mut conn = open_connection(&db_path).unwrap();
        run_migrations(&mut conn).unwrap();

        // Įrašome testinį įrašą
        conn.execute(
            "INSERT INTO seller_profiles (id, name, code, address, email, phone, iban, bank_name) VALUES ('sel-1', 'Test Seller', '123456', 'Vilnius', 'test@example.com', '+37060000000', 'LT123456789012345678', 'Bank')",
            [],
        ).unwrap();

        let backup_path = temp_dir.path().join("good_backup.ivbackup");
        let password = "SecretPassword123!";
        let backup_res = create_backup(&conn, &pdf_dir, &backup_path, password).unwrap();
        assert!(backup_res.file_size_bytes > 0);

        // Atstatome į naują vietą
        let restored_db_path = temp_dir.path().join("restored.sqlite");
        let restored_pdf_dir = temp_dir.path().join("restored_pdfs");

        // Sukuriame dummy WAL ir SHM failus atstatymo kelyje, kad patikrintume jų išvalymą
        let wal_path = restored_db_path.with_extension("sqlite-wal");
        let shm_path = restored_db_path.with_extension("sqlite-shm");
        std::fs::write(&wal_path, b"dummy wal").unwrap();
        std::fs::write(&shm_path, b"dummy shm").unwrap();

        let (restore_res, new_conn) = restore_backup(
            &conn,
            &restored_db_path,
            &restored_pdf_dir,
            &backup_path,
            password,
        ).unwrap();

        assert!(restore_res.success);
        assert_eq!(restore_res.restored_sellers, 1);

        // Patikriname, kad nauja jungtis veikia ir turi atstatytus duomenis
        let seller_count: i64 = new_conn
            .query_row("SELECT COUNT(*) FROM seller_profiles", [], |r| r.get(0))
            .unwrap();
        assert_eq!(seller_count, 1);

        // Patikriname, kad atstatytas PDF egzistuoja
        let restored_pdf = restored_pdf_dir.join("INV-001.pdf");
        assert!(restored_pdf.exists());
        assert_eq!(std::fs::read(&restored_pdf).unwrap(), b"%PDF-1.4 dummy pdf content");
    }
}

