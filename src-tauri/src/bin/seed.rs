use chrono::{Duration, Local, NaiveDate};
use iv_sistema_lib::db::connection::open_connection;
use iv_sistema_lib::db::migrations::run_migrations;
use iv_sistema_lib::db::repositories::client_repo::save_client;
use iv_sistema_lib::db::repositories::invoice_repo::{issue_invoice, save_draft};
use iv_sistema_lib::db::repositories::payment_repo::record_payment;
use iv_sistema_lib::db::repositories::seller_repo::save_seller;
use iv_sistema_lib::db::repositories::settings_repo::set_setting;
use iv_sistema_lib::domain::contracts::{
    InvoiceDetail, InvoiceItemInput, RecordPaymentRequest, SaveClientRequest, SaveDraftRequest,
    SaveSellerProfileRequest,
};
use iv_sistema_lib::error::AppError;
use rusqlite::{params, Connection};
use std::path::PathBuf;

const SELLER_ID: &str = "seed-seller";
const SERIES_ID: &str = "seed-invoice-series";
const TAX_ID: &str = "seed-tax-21";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db_path = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or(default_db_path()?);
    let mut conn = open_connection(&db_path)?;
    run_migrations(&mut conn)?;

    seed_profiles(&mut conn)?;
    let today = Local::now().date_naive();

    if let Some(invoice) = seed_invoice(
        &mut conn,
        "seed-invoice-paid",
        "seed-client-baltic",
        today - Duration::days(60),
        today - Duration::days(46),
        vec![item("Elektroninės parduotuvės kūrimas", 1_000_000, 185_000)],
        true,
    )? {
        record_payment(
            &mut conn,
            &RecordPaymentRequest {
                invoice_id: invoice.invoice.id,
                amount_cents: invoice.invoice.total_cents,
                payment_date: date(today - Duration::days(55)),
                payment_method: "bank_transfer".into(),
                reference_number: Some("TEST-PAID-001".into()),
                notes: Some("Testinis pilnas apmokėjimas".into()),
            },
        )?;
    }

    if let Some(invoice) = seed_invoice(
        &mut conn,
        "seed-invoice-partial",
        "seed-client-nemunas",
        today - Duration::days(20),
        today - Duration::days(6),
        vec![
            item("Apskaitos sistemos diegimas", 1_000_000, 120_000),
            item("Darbuotojų mokymai", 4_000_000, 8_500),
        ],
        true,
    )? {
        record_payment(
            &mut conn,
            &RecordPaymentRequest {
                invoice_id: invoice.invoice.id,
                amount_cents: 50_000,
                payment_date: date(today - Duration::days(10)),
                payment_method: "bank_transfer".into(),
                reference_number: Some("TEST-PARTIAL-001".into()),
                notes: Some("Testinis dalinis apmokėjimas".into()),
            },
        )?;
    }

    seed_invoice(
        &mut conn,
        "seed-invoice-overdue",
        "seed-client-austeja",
        today - Duration::days(45),
        today - Duration::days(31),
        vec![item("Grafinio dizaino paslaugos", 12_000_000, 4_500)],
        true,
    )?;
    seed_invoice(
        &mut conn,
        "seed-invoice-unpaid",
        "seed-client-baltic",
        today - Duration::days(5),
        today + Duration::days(9),
        vec![item("Sistemos priežiūra", 1_000_000, 49_900)],
        true,
    )?;
    seed_invoice(
        &mut conn,
        "seed-invoice-draft",
        "seed-client-nemunas",
        today,
        today + Duration::days(14),
        vec![item("Konsultacija", 3_000_000, 7_500)],
        false,
    )?;

    println!("Test data seeded into {}", db_path.display());
    Ok(())
}

fn default_db_path() -> Result<PathBuf, std::env::VarError> {
    Ok(PathBuf::from(std::env::var("HOME")?)
        .join("Library/Application Support/lt.ivsistema.app/iv_sistema.sqlite"))
}

fn seed_profiles(conn: &mut Connection) -> Result<(), AppError> {
    save_seller(
        conn,
        &SaveSellerProfileRequest {
            id: Some(SELLER_ID.into()),
            name: "MB Testinė studija".into(),
            code: "TEST-306000001".into(),
            vat_code: Some("LT100099999999".into()),
            address: "Gedimino pr. 1, Vilnius".into(),
            email: "test@ivsistema.local".into(),
            phone: "+37060000000".into(),
            iban: "LT121000011101001000".into(),
            bank_name: "Testinis bankas".into(),
            is_vat_payer: true,
            logo_data_url: None,
            is_active: true,
        },
    )?;

    conn.execute(
        "INSERT OR IGNORE INTO document_series
         (id, seller_profile_id, doc_type, series, next_number, digit_count, is_active)
         VALUES (?1, ?2, 'invoice', 'TEST', 1, 4, 1)",
        params![SERIES_ID, SELLER_ID],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO tax_profiles
         (id, seller_profile_id, name, rate_basis_points, scheme_code, is_default, is_active)
         VALUES (?1, ?2, 'Standartinis PVM 21%', 2100, 'STANDARD_21', 1, 1)",
        params![TAX_ID, SELLER_ID],
    )?;
    set_setting(conn, "active_seller_id", SELLER_ID)?;

    for client in [
        SaveClientRequest {
            id: Some("seed-client-baltic".into()),
            client_type: "company".into(),
            name: "UAB Baltic Solutions".into(),
            code: Some("TEST-305000001".into()),
            vat_code: Some("LT100088888888".into()),
            address: "Konstitucijos pr. 12, Vilnius".into(),
            email: Some("apskaita@baltic.test".into()),
            phone: Some("+37061111111".into()),
            notes: Some("Testinis klientas".into()),
            is_archived: false,
        },
        SaveClientRequest {
            id: Some("seed-client-nemunas".into()),
            client_type: "company".into(),
            name: "UAB Nemuno prekyba".into(),
            code: Some("TEST-305000002".into()),
            vat_code: None,
            address: "Laisvės al. 25, Kaunas".into(),
            email: Some("info@nemunas.test".into()),
            phone: Some("+37062222222".into()),
            notes: None,
            is_archived: false,
        },
        SaveClientRequest {
            id: Some("seed-client-austeja".into()),
            client_type: "individual".into(),
            name: "Austėja Testaitė".into(),
            code: None,
            vat_code: None,
            address: "Taikos pr. 8, Klaipėda".into(),
            email: Some("austeja@example.test".into()),
            phone: None,
            notes: Some("Testinis fizinis asmuo".into()),
            is_archived: false,
        },
        SaveClientRequest {
            id: Some("seed-client-archived".into()),
            client_type: "company".into(),
            name: "UAB Senas testas".into(),
            code: Some("TEST-305000003".into()),
            vat_code: None,
            address: "Senoji g. 1, Šiauliai".into(),
            email: None,
            phone: None,
            notes: Some("Testinis archyvuotas klientas".into()),
            is_archived: true,
        },
    ] {
        save_client(conn, &client)?;
    }
    Ok(())
}

fn seed_invoice(
    conn: &mut Connection,
    id: &str,
    client_id: &str,
    issue_date: NaiveDate,
    due_date: NaiveDate,
    items: Vec<InvoiceItemInput>,
    issue: bool,
) -> Result<Option<InvoiceDetail>, AppError> {
    let exists: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM invoices WHERE id = ?1)",
        [id],
        |row| row.get(0),
    )?;
    if exists {
        return Ok(None);
    }

    let detail = save_draft(
        conn,
        &SaveDraftRequest {
            id: Some(id.into()),
            seller_profile_id: SELLER_ID.into(),
            client_id: client_id.into(),
            series_id: Some(SERIES_ID.into()),
            issue_date: date(issue_date),
            service_date: date(issue_date),
            due_date: date(due_date),
            notes: Some("Automatiškai sugeneruoti testiniai duomenys".into()),
            payment_terms: Some("Banko pavedimu".into()),
            items,
        },
    )?;

    if issue {
        issue_invoice(conn, &detail.invoice.id, SERIES_ID).map(Some)
    } else {
        Ok(Some(detail))
    }
}

fn item(description: &str, quantity_micros: i64, unit_price_cents: i64) -> InvoiceItemInput {
    InvoiceItemInput {
        id: None,
        description: description.into(),
        unit: "vnt.".into(),
        quantity_micros,
        unit_price_cents,
        tax_rate_basis_points: 2100,
        tax_profile_id: Some(TAX_ID.into()),
    }
}

fn date(value: NaiveDate) -> String {
    value.format("%Y-%m-%d").to_string()
}
