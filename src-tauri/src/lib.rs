pub mod backup;
pub mod commands;
pub mod db;
pub mod domain;
pub mod error;
pub mod logging;
pub mod pdf;

use commands::backup::{create_backup_cmd, restore_backup_cmd};
use commands::clients::{
    archive_client_cmd, get_client_cmd, get_clients_cmd, save_client_cmd,
};
use commands::exports::{export_clients_csv_cmd, export_invoices_csv_cmd};
use commands::invoices::{
    create_credit_note_cmd, delete_draft_cmd, get_invoice_detail_cmd, get_invoices_cmd,
    issue_invoice_cmd, save_draft_cmd,
};
use commands::payments::{
    get_payments_by_invoice_cmd, record_payment_cmd, reverse_payment_cmd,
};
use commands::pdf::{get_invoice_pdf_bytes_cmd, save_invoice_pdf_to_path_cmd};
use commands::reports::{get_dashboard_summary_cmd, get_report_summary_cmd};
use commands::sellers::{get_seller_cmd, get_sellers_cmd, save_seller_cmd};
use commands::series::{get_series_cmd, save_series_cmd};
use commands::settings::{get_app_storage_info_cmd, get_setting_cmd, set_setting_cmd};
use commands::tax_profiles::{get_tax_profiles_cmd, save_tax_profile_cmd};

use db::connection::{open_connection, run_integrity_check};
use db::migrations::run_migrations;
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::Manager;

pub struct AppState {
    pub conn: Mutex<Connection>,
    pub db_path: PathBuf,
    pub pdf_dir: PathBuf,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| PathBuf::from("./iv_data"));

            std::fs::create_dir_all(&app_data_dir)?;

            let db_path = app_data_dir.join("iv_sistema.sqlite");
            let pdf_dir = app_data_dir.join("pdfs");
            std::fs::create_dir_all(&pdf_dir)?;

            let mut conn = open_connection(&db_path)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;

            // Vykdome migracijas ir vientisumo patikrą
            run_migrations(&mut conn)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;

            let is_ok = run_integrity_check(&conn)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;
            if !is_ok {
                eprintln!("[IV Sistema] Įspėjimas: SQLite quick_check negrąžino 'ok'");
            }

            app.manage(AppState {
                conn: Mutex::new(conn),
                db_path,
                pdf_dir,
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_sellers_cmd,
            get_seller_cmd,
            save_seller_cmd,
            get_clients_cmd,
            get_client_cmd,
            save_client_cmd,
            archive_client_cmd,
            get_tax_profiles_cmd,
            save_tax_profile_cmd,
            get_series_cmd,
            save_series_cmd,
            get_invoices_cmd,
            get_invoice_detail_cmd,
            save_draft_cmd,
            delete_draft_cmd,
            issue_invoice_cmd,
            create_credit_note_cmd,
            get_payments_by_invoice_cmd,
            record_payment_cmd,
            reverse_payment_cmd,
            get_dashboard_summary_cmd,
            get_report_summary_cmd,
            get_invoice_pdf_bytes_cmd,
            save_invoice_pdf_to_path_cmd,
            create_backup_cmd,
            restore_backup_cmd,
            export_invoices_csv_cmd,
            export_clients_csv_cmd,
            get_setting_cmd,
            set_setting_cmd,
            get_app_storage_info_cmd,
        ])
        .run(tauri::generate_context!())
        .expect("Klaida paleidžiant IV Sistema Tauri programą");
}
