use iv_sistema_lib::backup::archive::create_backup;
use iv_sistema_lib::backup::restore::restore_backup;
use iv_sistema_lib::db::connection::open_connection;
use iv_sistema_lib::db::migrations::run_migrations;
use iv_sistema_lib::db::repositories::client_repo::save_client;
use iv_sistema_lib::db::repositories::invoice_repo::{
    create_credit_note, get_invoice_detail, issue_invoice, list_invoices, save_draft,
};
use iv_sistema_lib::db::repositories::payment_repo::{record_payment, reverse_payment};
use iv_sistema_lib::db::repositories::report_repo::{get_dashboard_summary, get_report_summary};
use iv_sistema_lib::db::repositories::seller_repo::save_seller;
use iv_sistema_lib::db::repositories::series_repo::list_series;
use iv_sistema_lib::domain::contracts::{
    CreateCreditNoteRequest, InvoiceItemInput, RecordPaymentRequest, ReversePaymentRequest,
    SaveClientRequest, SaveDraftRequest, SaveSellerProfileRequest,
};
use tempfile::tempdir;

#[test]
fn test_complete_invoice_lifecycle_and_triggers() {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("test_lifecycle.db");

    let mut conn = open_connection(&db_path).unwrap();
    run_migrations(&mut conn).unwrap();

    // 1. Sukuriame pardavėją (automatiškai sukuria numatytąsias SF ir KS serijas)
    let seller = save_seller(
        &mut conn,
        &SaveSellerProfileRequest {
            id: None,
            name: "Jonas Jonaitis".into(),
            code: "39001010000".into(),
            address: "Gedimino pr. 1, Vilnius".into(),
            iban: "LT123456789012345678".into(),
            bank_name: "Swedbank".into(),
            email: "jonas@example.lt".into(),
            phone: "+37060000000".into(),
            logo_data_url: None,
            is_active: true,
            default_hourly_rate_cents: None,
            is_health_insured: true,
            income_recognition: "cash".into(),
            tax_profile: None,
        },
    )
    .unwrap();

    // 2. Sukuriame pirkėją
    let client = save_client(
        &mut conn,
        &SaveClientRequest {
            id: None,
            client_type: "company".into(),
            name: "UAB Verslas".into(),
            code: Some("300000001".into()),
            address: "Savanorių pr. 10, Kaunas".into(),
            email: Some("info@verslas.lt".into()),
            phone: None,
            notes: None,
            is_archived: false,
        },
    )
    .unwrap();

    // 3. Gauname sukurtas serijas
    let all_series = list_series(&conn, &seller.id).unwrap();
    let series = all_series.iter().find(|s| s.doc_type == "invoice").unwrap();
    let credit_series = all_series.iter().find(|s| s.doc_type == "credit_note").unwrap();

    // 4. Išsaugome juodraštį
    let draft = save_draft(
        &mut conn,
        &SaveDraftRequest {
            id: None,
            seller_profile_id: seller.id.clone(),
            client_id: client.id.clone(),
            series_id: Some(series.id.clone()),
            issue_date: "2000-01-01".into(),
            service_date: "2000-01-01".into(),
            due_date: "2000-01-02".into(),
            notes: Some("Ačiū už bendradarbiavimą".into()),
            payment_terms: Some("Pavedimu".into()),
            items: vec![
                InvoiceItemInput {
                    id: None,
                    description: "Programavimo paslaugos".into(),
                    unit: "val.".into(),
                    quantity_micros: 10_000_000, // 10 val.
                    unit_price_cents: 5000,      // 50.00 € / val.
                },
                InvoiceItemInput {
                    id: None,
                    description: "Konsultacijos".into(),
                    unit: "val.".into(),
                    quantity_micros: 2_000_000, // 2 val.
                    unit_price_cents: 8000,     // 80.00 € / val.
                },
            ],
        },
    )
    .unwrap();

    assert_eq!(draft.invoice.status, "draft");
    assert_eq!(draft.invoice.subtotal_cents, 66000); // 500.00 + 160.00 = 660.00 €
    assert_eq!(draft.invoice.total_cents, 66000);    // 660.00 €

    // 5. Išrašome sąskaitą faktūrą
    let issued = issue_invoice(&mut conn, &draft.invoice.id, &series.id).unwrap();
    assert_eq!(issued.invoice.status, "issued");
    assert_eq!(issued.invoice.full_number.as_deref(), Some("IV-0001"));
    assert!(issued.invoice.canonical_hash.is_some());

    // 6. Tikriname SQLite immutability trigerį (tiesioginis UPDATE privalo nukristi)
    let trigger_res = conn.execute(
        "UPDATE invoices SET total_cents = 0 WHERE id = ?1",
        [&issued.invoice.id],
    );
    assert!(trigger_res.is_err(), "Triggeris privalėjo užblokuoti issued sąskaitos modifikavimą");

    // 7. Užregistruojame dalinį mokėjimą
    let p1 = record_payment(
        &mut conn,
        &RecordPaymentRequest {
            invoice_id: issued.invoice.id.clone(),
            amount_cents: 30000, // 300.00 €
            payment_date: "2026-08-27".into(),
            payment_method: "bank_transfer".into(),
            reference_number: Some("BANK-12345".into()),
            notes: None,
        },
    )
    .unwrap();

    let detail_after_p1 = get_invoice_detail(&conn, &issued.invoice.id).unwrap();
    assert_eq!(detail_after_p1.invoice.paid_cents, 30000);
    assert_eq!(detail_after_p1.invoice.payment_status, "overdue");

    // 8. Atšaukiame mokėjimą (reversas)
    let _reversal = reverse_payment(
        &mut conn,
        &ReversePaymentRequest {
            payment_id: p1.id.clone(),
            reason: "Klaidingas pavedimas".into(),
        },
    )
    .unwrap();

    let detail_after_rev = get_invoice_detail(&conn, &issued.invoice.id).unwrap();
    assert_eq!(detail_after_rev.invoice.paid_cents, 0);
    assert_eq!(detail_after_rev.invoice.payment_status, "overdue");

    // 9. Dalinė kreditinė turi sumažinti likusią skolą, bet jos nepanaikinti.
    let partial_credit = create_credit_note(
        &mut conn,
        &CreateCreditNoteRequest {
            original_invoice_id: issued.invoice.id.clone(),
            series_id: credit_series.id.clone(),
            issue_date: "2026-08-28".into(),
            reason: "Klaidų taisymas".into(),
            items: vec![InvoiceItemInput {
                id: None,
                description: "Programavimo paslaugų atšaukimas".into(),
                unit: "val.".into(),
                quantity_micros: 6_000_000, // 300.00 €
                unit_price_cents: 5000,
            }],
        },
    )
    .unwrap();

    assert_eq!(partial_credit.invoice.status, "issued");
    assert_eq!(partial_credit.invoice.kind, "credit_note");
    assert_eq!(partial_credit.invoice.full_number.as_deref(), Some("KS-0001"));
    assert_eq!(partial_credit.invoice.total_cents, -30000); // -300.00 €

    let partially_credited = get_invoice_detail(&conn, &issued.invoice.id).unwrap();
    assert_eq!(partially_credited.invoice.credited_cents, 30000);
    assert_eq!(partially_credited.invoice.payment_status, "overdue");
    let dashboard = get_dashboard_summary(&conn, Some(&seller.id)).unwrap();
    assert_eq!(dashboard.outstanding_cents, 36000);
    assert_eq!(dashboard.overdue_cents, 36000);

    // Antroji kreditinė padengia likutį ir turi panaikinti skolą iš suvestinių.
    let credit_doc = create_credit_note(
        &mut conn,
        &CreateCreditNoteRequest {
            original_invoice_id: issued.invoice.id.clone(),
            series_id: credit_series.id.clone(),
            issue_date: "2026-08-28".into(),
            reason: "Visos sąskaitos atšaukimas".into(),
            items: vec![InvoiceItemInput {
                id: None,
                description: "Likusių programavimo paslaugų atšaukimas".into(),
                unit: "val.".into(),
                quantity_micros: 7_200_000, // 360.00 €
                unit_price_cents: 5000,
            }],
        },
    )
    .unwrap();

    assert_eq!(credit_doc.invoice.full_number.as_deref(), Some("KS-0002"));
    assert_eq!(credit_doc.invoice.total_cents, -36000); // -360.00 €

    // Visiškai sukredituota pradelsta SF nebeturi būti rodoma kaip skola jokioje suvestinėje.
    let settled_detail = get_invoice_detail(&conn, &issued.invoice.id).unwrap();
    assert_eq!(settled_detail.invoice.paid_cents, 0);
    assert_eq!(settled_detail.invoice.credited_cents, 66000);
    assert_eq!(settled_detail.invoice.payment_status, "credited");

    let overdue_list = list_invoices(
        &conn,
        &iv_sistema_lib::domain::contracts::InvoiceFilterQuery {
            seller_profile_id: Some(seller.id.clone()),
            client_id: None,
            status: Some("issued".into()),
            payment_status: Some("overdue".into()),
            kind: Some("invoice".into()),
            date_from: None,
            date_to: None,
            search: None,
            sort_by: None,
            sort_direction: None,
            page: Some(1),
            page_size: Some(10),
        },
    )
    .unwrap();
    assert!(overdue_list.invoices.is_empty());
    assert_eq!(overdue_list.total_count, 0);

    let dashboard = get_dashboard_summary(&conn, Some(&seller.id)).unwrap();
    assert_eq!(dashboard.outstanding_cents, 0);
    assert_eq!(dashboard.overdue_cents, 0);
    assert_eq!(dashboard.overdue_count, 0);

    let report = get_report_summary(&conn, Some(&seller.id), "2000-01-01", "2099-12-31").unwrap();
    assert_eq!(report.aging.total_outstanding_cents, 0);
    assert_eq!(report.aging.overdue_30_cents, 0);
    assert_eq!(report.aging.overdue_60_cents, 0);
    assert_eq!(report.aging.overdue_90_plus_cents, 0);

    // 10. Tikriname serijos tipo validaciją (SF negalima išrašyti su KS serija)
    let bad_series_draft = save_draft(
        &mut conn,
        &SaveDraftRequest {
            id: None,
            seller_profile_id: seller.id.clone(),
            client_id: client.id.clone(),
            series_id: Some(credit_series.id.clone()),
            issue_date: "2026-08-26".into(),
            service_date: "2026-08-26".into(),
            due_date: "2026-09-09".into(),
            notes: None,
            payment_terms: None,
            items: vec![InvoiceItemInput {
                id: None,
                description: "Test".into(),
                unit: "vnt.".into(),
                quantity_micros: 1_000_000,
                unit_price_cents: 1000,
            }],
        },
    )
    .unwrap();
    let bad_issue_res = issue_invoice(&mut conn, &bad_series_draft.invoice.id, &credit_series.id);
    assert!(bad_issue_res.is_err(), "Turėjo nepavykti išrašyti sąskaitos su netinkamo tipo serija");

    // Nulinės vertės sąskaita yra išrašoma ir iškart laikoma apmokėta.
    let zero_draft = save_draft(
        &mut conn,
        &SaveDraftRequest {
            id: None,
            seller_profile_id: seller.id.clone(),
            client_id: client.id.clone(),
            series_id: Some(series.id.clone()),
            issue_date: "2026-08-26".into(),
            service_date: "2026-08-26".into(),
            due_date: "2026-09-09".into(),
            notes: None,
            payment_terms: None,
            items: vec![InvoiceItemInput {
                id: None,
                description: "Nemokama paslauga".into(),
                unit: "vnt.".into(),
                quantity_micros: 1_000_000,
                unit_price_cents: 0,
            }],
        },
    )
    .unwrap();
    let zero_issued = issue_invoice(&mut conn, &zero_draft.invoice.id, &series.id).unwrap();
    assert_eq!(zero_issued.invoice.payment_status, "paid");
    let paid_list = list_invoices(
        &conn,
        &iv_sistema_lib::domain::contracts::InvoiceFilterQuery {
            seller_profile_id: Some(seller.id.clone()),
            client_id: None,
            status: Some("issued".into()),
            payment_status: Some("paid".into()),
            kind: None,
            date_from: None,
            date_to: None,
            search: None,
            sort_by: None,
            sort_direction: None,
            page: Some(1),
            page_size: Some(10),
        },
    )
    .unwrap();
    assert!(paid_list.invoices.iter().any(|invoice| invoice.id == zero_issued.invoice.id));

    // 11. Tikriname snapshot atsparumą: atnaujinus pirkėją, išrašytos sąskaitos get_invoice_detail turi rodyti seną snapshot
    save_client(
        &mut conn,
        &SaveClientRequest {
            id: Some(client.id.clone()),
            client_type: "company".into(),
            name: "UAB Pakeistas Pavadinimas".into(),
            code: Some("300000001".into()),
            address: "Naujas Adresas 1".into(),
            email: Some("naujas@verslas.lt".into()),
            phone: None,
            notes: None,
            is_archived: false,
        },
    )
    .unwrap();

    let issued_detail = get_invoice_detail(&conn, &issued.invoice.id).unwrap();
    assert_eq!(issued_detail.client.unwrap().name, "UAB Verslas", "Išrašytos sąskaitos pirkėjas turi likti nepakitęs iš snapshot");

    // 12. Tikriname list_invoices SQL filtravimą pagal payment_status
    let credited_list = list_invoices(
        &conn,
        &iv_sistema_lib::domain::contracts::InvoiceFilterQuery {
            seller_profile_id: Some(seller.id.clone()),
            client_id: None,
            status: Some("issued".into()),
            payment_status: Some("credited".into()),
            kind: None,
            date_from: None,
            date_to: None,
            search: None,
            sort_by: None,
            sort_direction: None,
            page: Some(1),
            page_size: Some(10),
        },
    )
    .unwrap();
    assert_eq!(credited_list.invoices.len(), 3);
    assert_eq!(credited_list.total_count, 3);

    // 13. Tikriname šifruotos atsarginės kopijos sukūrimą ir atstatymą
    let pdf_dir = dir.path().join("pdfs");
    std::fs::create_dir_all(&pdf_dir).unwrap();
    let backup_file = dir.path().join("backup.ivbackup");
    let password = "SuperSecretPassword123!";

    let backup_res = create_backup(&conn, &pdf_dir, &backup_file, password).unwrap();
    assert!(backup_res.file_size_bytes > 0);
    assert!(!backup_res.checksum_sha256.is_empty());

    // Išvalome DB ir atstatome
    let restore_dir = dir.path().join("restore_test");
    std::fs::create_dir_all(&restore_dir).unwrap();
    let target_db = restore_dir.join("restored.db");
    let target_pdfs = restore_dir.join("restored_pdfs");

    let (restore_res, _new_conn) = restore_backup(&conn, &target_db, &target_pdfs, &backup_file, password).unwrap();
    assert_eq!(restore_res.restored_invoices, 5);
    assert_eq!(restore_res.restored_clients, 1);

    // Pagal pinigų principą vien išrašytos sąskaitos nėra 2026 m. mokesčių bazė.
    conn.execute(
        "INSERT INTO invoices (id, seller_profile_id, client_id, kind, status, issue_date, service_date, due_date, total_cents)
         VALUES ('invoice-2025', ?1, ?2, 'invoice', 'issued', '2025-12-31', '2025-12-31', '2026-01-14', 12500),
                ('invoice-2026', ?1, ?2, 'invoice', 'issued', '2026-12-31', '2026-12-31', '2027-01-14', 50000),
                ('invoice-2027', ?1, ?2, 'invoice', 'issued', '2027-01-01', '2027-01-01', '2027-01-15', 75000)",
        [&seller.id, &client.id],
    )
    .unwrap();

    let dashboard = get_dashboard_summary(&conn, Some(&seller.id)).unwrap();
    assert_eq!(dashboard.total_revenue_cents, 137500);
    assert_eq!(dashboard.tax_year_revenue_cents, 0);

    // Ataskaitos laikotarpis neturi pakeisti metinės mokesčių bazės.
    let report = get_report_summary(&conn, Some(&seller.id), "2026-08-01", "2026-08-31").unwrap();
    assert_eq!(report.tax_year_revenue_cents, 0);
}

#[test]
fn reports_distinguish_invoice_accrual_from_cash_collections_by_month() {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("test_reports.db");
    let mut conn = open_connection(&db_path).unwrap();
    run_migrations(&mut conn).unwrap();

    conn.execute(
        "INSERT INTO seller_profiles (id, name, code, address, email, phone, iban, bank_name, is_active)
         VALUES ('seller-1', 'Pardavėjas', '123456789', 'Adresas 1', 'seller@test.lt', '+37060000000', 'LT123', 'Bankas', 1)",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO clients (id, client_type, name, address, is_archived)
         VALUES ('client-1', 'company', 'Klientas', 'Adresas 2', 0)",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO invoices (id, seller_profile_id, client_id, kind, status, issue_date, service_date, due_date, subtotal_cents, total_cents)
         VALUES ('june-invoice', 'seller-1', 'client-1', 'invoice', 'issued', '2026-06-10', '2026-06-10', '2026-06-24', 10000, 10000)",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO payments (id, invoice_id, amount_cents, payment_date)
         VALUES ('may-payment', 'june-invoice', 2500, '2026-05-31'),
                ('july-payment', 'june-invoice', 10000, '2026-07-15'),
                ('august-payment', 'june-invoice', 30000, '2026-08-01')",
        [],
    )
    .unwrap();

    for seller_id in [Some("seller-1"), None] {
        let report = get_report_summary(&conn, seller_id, "2026-06-01", "2026-07-31").unwrap();
        assert_eq!(report.top_clients[0].total_cents, 10000);
        assert_eq!(report.top_clients[0].paid_cents, 42500);
        assert_eq!(
            report.monthly_breakdown,
            vec![
                iv_sistema_lib::domain::contracts::MonthlyRevenuePoint {
                    month: "2026-06".into(),
                    subtotal_cents: 10000,
                    total_cents: 10000,
                    collected_cents: 0,
                    count: 1,
                },
                iv_sistema_lib::domain::contracts::MonthlyRevenuePoint {
                    month: "2026-07".into(),
                    subtotal_cents: 0,
                    total_cents: 0,
                    collected_cents: 10000,
                    count: 0,
                },
            ]
        );
    }
}
