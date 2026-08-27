use iv_sistema_lib::db::connection::open_in_memory;
use iv_sistema_lib::db::migrations::run_migrations;
use iv_sistema_lib::db::repositories::client_repo::save_client;
use iv_sistema_lib::db::repositories::invoice_repo::{
    create_credit_note, get_invoice_detail, issue_invoice, save_draft,
};
use iv_sistema_lib::db::repositories::payment_repo::{record_payment, reverse_payment};
use iv_sistema_lib::db::repositories::report_repo::{
    get_dashboard_summary, get_report_summary, get_tax_year_income_cents,
};
use iv_sistema_lib::db::repositories::seller_repo::save_seller;
use iv_sistema_lib::db::repositories::series_repo::list_series;
use iv_sistema_lib::domain::contracts::{
    CreateCreditNoteRequest, InvoiceItemInput, RecordPaymentRequest, ReversePaymentRequest,
    SaveClientRequest, SaveDraftRequest, SaveSellerProfileRequest,
};
use iv_sistema_lib::error::AppError;
use chrono::{Datelike, Local};

#[test]
fn tax_income_uses_payment_date_for_cash_and_service_date_for_accrual() {
    let mut conn = open_in_memory().unwrap();
    run_migrations(&mut conn).unwrap();

    conn.execute(
        "INSERT INTO seller_profiles (id, name, code, address, email, phone, iban, bank_name)
         VALUES ('seller', 'Pardavėjas', '123', 'Adresas', 'seller@test.lt', '+37060000000', 'LT123', 'Bankas')",
        [],
    ).unwrap();
    conn.execute(
        "INSERT INTO clients (id, client_type, name, address) VALUES ('client', 'company', 'Klientas', 'Adresas')",
        [],
    ).unwrap();
    conn.execute(
        "INSERT INTO invoices (id, seller_profile_id, client_id, kind, status, issue_date, service_date, due_date, total_cents)
         VALUES ('paid-in-2027', 'seller', 'client', 'invoice', 'issued', '2026-12-20', '2026-12-20', '2027-01-10', 1000000),
                ('earned-in-2027', 'seller', 'client', 'invoice', 'issued', '2026-12-20', '2027-01-10', '2027-01-10', 2000000),
                ('earned-in-2026', 'seller', 'client', 'invoice', 'issued', '2025-12-20', '2026-01-10', '2026-01-10', 3000000)",
        [],
    ).unwrap();
    conn.execute(
        "INSERT INTO payments (id, invoice_id, amount_cents, payment_date)
         VALUES ('payment-2027', 'paid-in-2027', 1000000, '2027-01-10')",
        [],
    ).unwrap();

    let cash_dashboard = get_dashboard_summary(&conn, Some("seller")).unwrap();
    let cash_report = get_report_summary(&conn, Some("seller"), "2026-01-01", "2026-12-31").unwrap();
    assert_eq!(cash_dashboard.tax_year_revenue_cents, 0);
    assert_eq!(cash_dashboard.tax_year, Local::now().year());
    assert_eq!(cash_report.tax_year_revenue_cents, 0);

    conn.execute("UPDATE seller_profiles SET income_recognition = 'accrual' WHERE id = 'seller'", []).unwrap();
    let accrual_dashboard = get_dashboard_summary(&conn, Some("seller")).unwrap();
    let accrual_report = get_report_summary(&conn, Some("seller"), "2026-01-01", "2026-12-31").unwrap();
    assert_eq!(accrual_dashboard.tax_year_revenue_cents, 4000000);
    assert_eq!(accrual_report.tax_year_revenue_cents, 4000000);
}

#[test]
fn test_accrual_to_cash_transition_restriction() {
    let mut conn = open_in_memory().unwrap();
    run_migrations(&mut conn).unwrap();

    let seller_req = SaveSellerProfileRequest {
        id: None,
        name: "Jonas Jonaitis".into(),
        code: "39001010000".into(),
        address: "Vilnius".into(),
        email: "jonas@test.lt".into(),
        phone: "+37060000000".into(),
        iban: "LT123456789012345678".into(),
        bank_name: "Swedbank".into(),
        logo_data_url: None,
        default_hourly_rate_cents: None,
        is_health_insured: true,
        income_recognition: "accrual".into(),
        tax_profile: None,
        is_active: true,
    };

    let seller = save_seller(&mut conn, &seller_req).unwrap();
    assert_eq!(seller.income_recognition, "accrual");

    // Bandymas pakeisti iš accrual į cash turi grąžinti validacijos klaidą (GPMĮ 8 str.)
    let update_to_cash = SaveSellerProfileRequest {
        id: Some(seller.id.clone()),
        income_recognition: "cash".into(),
        ..seller_req.clone()
    };
    let err = save_seller(&mut conn, &update_to_cash).unwrap_err();
    match err {
        AppError::Validation(msg) => {
            assert!(msg.contains("GPMĮ 8 str."));
        }
        _ => panic!("Expected Validation error, got {:?}", err),
    }

    // Atnaujinimas paliekant accrual turi pavykti
    let update_accrual = SaveSellerProfileRequest {
        id: Some(seller.id.clone()),
        name: "Jonas Jonaitis Atnaujintas".into(),
        income_recognition: "accrual".into(),
        ..seller_req.clone()
    };
    let updated = save_seller(&mut conn, &update_accrual).unwrap();
    assert_eq!(updated.name, "Jonas Jonaitis Atnaujintas");
    assert_eq!(updated.income_recognition, "accrual");

    // Perėjimas iš cash į accrual yra leistinas
    let cash_seller = save_seller(
        &mut conn,
        &SaveSellerProfileRequest {
            id: None,
            income_recognition: "cash".into(),
            ..seller_req.clone()
        },
    )
    .unwrap();
    let switch_to_accrual = SaveSellerProfileRequest {
        id: Some(cash_seller.id.clone()),
        income_recognition: "accrual".into(),
        ..seller_req
    };
    let switched = save_seller(&mut conn, &switch_to_accrual).unwrap();
    assert_eq!(switched.income_recognition, "accrual");
}

#[test]
fn test_cash_principle_credit_note_and_refund_scenario() {
    let mut conn = open_in_memory().unwrap();
    run_migrations(&mut conn).unwrap();

    let seller = save_seller(
        &mut conn,
        &SaveSellerProfileRequest {
            id: None,
            name: "Pinigų Pardavėjas".into(),
            code: "39001010001".into(),
            address: "Vilnius".into(),
            email: "seller_cash@test.lt".into(),
            phone: "+37060000001".into(),
            iban: "LT123456789012345678".into(),
            bank_name: "SEB".into(),
            logo_data_url: None,
            default_hourly_rate_cents: None,
            is_health_insured: true,
            income_recognition: "cash".into(),
            tax_profile: None,
            is_active: true,
        },
    )
    .unwrap();

    let client = save_client(
        &mut conn,
        &SaveClientRequest {
            id: None,
            client_type: "company".into(),
            name: "UAB Pirkėjas".into(),
            code: Some("300000002".into()),
            address: "Kaunas".into(),
            email: Some("pirkejas@test.lt".into()),
            phone: None,
            notes: None,
            is_archived: false,
        },
    )
    .unwrap();

    let all_series = list_series(&conn, &seller.id).unwrap();
    let inv_series = all_series.iter().find(|s| s.doc_type == "invoice").unwrap();
    let credit_series = all_series.iter().find(|s| s.doc_type == "credit_note").unwrap();

    // 1. Sukuriame sąskaitą 1000 € (100 000 ct) 2026 m.
    let draft = save_draft(
        &mut conn,
        &SaveDraftRequest {
            id: None,
            seller_profile_id: seller.id.clone(),
            client_id: client.id.clone(),
            series_id: Some(inv_series.id.clone()),
            issue_date: "2026-01-15".into(),
            service_date: "2026-01-15".into(),
            due_date: "2026-01-30".into(),
            notes: None,
            payment_terms: None,
            items: vec![InvoiceItemInput {
                id: None,
                description: "IT paslaugos".into(),
                unit: "vnt.".into(),
                quantity_micros: 1_000_000,
                unit_price_cents: 100_000, // 1000.00 €
            }],
        },
    )
    .unwrap();

    let issued = issue_invoice(&mut conn, &draft.invoice.id, &inv_series.id).unwrap();
    assert_eq!(issued.invoice.total_cents, 100_000);

    // 2. Registruojame 1000 € mokėjimą 2026-02-01
    let original_payment = record_payment(
        &mut conn,
        &RecordPaymentRequest {
            invoice_id: issued.invoice.id.clone(),
            amount_cents: 100_000,
            payment_date: "2026-02-01".into(),
            payment_method: "bank_transfer".into(),
            reference_number: None,
            notes: None,
        },
    )
    .unwrap();

    // 2026 m. mokestinės pajamos = 1000 € (100 000 ct)
    assert_eq!(
        get_tax_year_income_cents(&conn, Some(&seller.id), 2026).unwrap(),
        100_000
    );
    let report_2026_before = get_report_summary(&conn, Some(&seller.id), "2026-01-01", "2026-12-31").unwrap();
    assert_eq!(report_2026_before.tax_year_revenue_cents, 100_000);

    // 3. Sukuriame kreditinę sąskaitą 200 € (20 000 ct)
    let credit_doc = create_credit_note(
        &mut conn,
        &CreateCreditNoteRequest {
            original_invoice_id: issued.invoice.id.clone(),
            series_id: credit_series.id.clone(),
            issue_date: "2026-02-20".into(),
            reason: "Dalinė nuolaida po derybų".into(),
            items: vec![InvoiceItemInput {
                id: None,
                description: "Nuolaida IT paslaugoms".into(),
                unit: "vnt.".into(),
                quantity_micros: 1_000_000,
                unit_price_cents: 20_000, // 200.00 €
            }],
        },
    )
    .unwrap();
    assert_eq!(credit_doc.invoice.total_cents, -20_000);

    // 4. Registruojame pinigų grąžinimą -200 € (-20 000 ct) 2026-03-01
    let refund_payment = record_payment(
        &mut conn,
        &RecordPaymentRequest {
            invoice_id: issued.invoice.id.clone(),
            amount_cents: -20_000,
            payment_date: "2026-03-01".into(),
            payment_method: "bank_transfer".into(),
            reference_number: None,
            notes: Some("Grąžinimas pagal kreditinę sąskaitą".into()),
        },
    )
    .unwrap();
    assert_eq!(refund_payment.amount_cents, -20_000);

    // Dalinis refundas negali leisti reversuoti visą originalų mokėjimą ir paversti balanso neigiamu.
    let reversal_err = reverse_payment(
        &mut conn,
        &ReversePaymentRequest {
            payment_id: original_payment.id,
            reason: "Mokėjimas buvo iš dalies grąžintas".into(),
        },
    )
    .unwrap_err();
    assert!(matches!(reversal_err, AppError::Validation(_)));
    assert_eq!(
        get_invoice_detail(&conn, &issued.invoice.id)
            .unwrap()
            .invoice
            .paid_cents,
        80_000
    );

    // 5. Patikriname, kad 2026 m. pinigų principo mokestinės pajamos tapo 800 € (80 000 ct)
    assert_eq!(
        get_tax_year_income_cents(&conn, Some(&seller.id), 2026).unwrap(),
        80_000
    );
    let report_2026_after = get_report_summary(&conn, Some(&seller.id), "2026-01-01", "2026-12-31").unwrap();
    assert_eq!(report_2026_after.tax_year_revenue_cents, 80_000);

    // Patikriname, kad negalima grąžinti daugiau nei likęs apmokėjimas (šiuo metu paid_cents = 80 000)
    let excessive_refund_err = record_payment(
        &mut conn,
        &RecordPaymentRequest {
            invoice_id: issued.invoice.id.clone(),
            amount_cents: -80_001,
            payment_date: "2026-03-05".into(),
            payment_method: "bank_transfer".into(),
            reference_number: None,
            notes: None,
        },
    )
    .unwrap_err();
    assert!(matches!(excessive_refund_err, AppError::Validation(_)));

    // Patikriname, kad 0 suma grąžina klaidą
    let zero_payment_err = record_payment(
        &mut conn,
        &RecordPaymentRequest {
            invoice_id: issued.invoice.id.clone(),
            amount_cents: 0,
            payment_date: "2026-03-05".into(),
            payment_method: "bank_transfer".into(),
            reference_number: None,
            notes: None,
        },
    )
    .unwrap_err();
    match zero_payment_err {
        AppError::Validation(msg) => assert_eq!(msg, "Mokėjimo suma negali būti 0"),
        _ => panic!("Expected Validation error"),
    }
}

#[test]
fn test_cash_principle_cross_year_refund() {
    let mut conn = open_in_memory().unwrap();
    run_migrations(&mut conn).unwrap();

    let seller = save_seller(
        &mut conn,
        &SaveSellerProfileRequest {
            id: None,
            name: "Pardavėjas 2".into(),
            code: "39001010002".into(),
            address: "Vilnius".into(),
            email: "seller2@test.lt".into(),
            phone: "+37060000002".into(),
            iban: "LT123456789012345678".into(),
            bank_name: "Luminor".into(),
            logo_data_url: None,
            default_hourly_rate_cents: None,
            is_health_insured: true,
            income_recognition: "cash".into(),
            tax_profile: None,
            is_active: true,
        },
    )
    .unwrap();

    let client = save_client(
        &mut conn,
        &SaveClientRequest {
            id: None,
            client_type: "company".into(),
            name: "UAB Pirkėjas 2".into(),
            code: Some("300000003".into()),
            address: "Klaipėda".into(),
            email: Some("pirkejas2@test.lt".into()),
            phone: None,
            notes: None,
            is_archived: false,
        },
    )
    .unwrap();

    let all_series = list_series(&conn, &seller.id).unwrap();
    let inv_series = all_series.iter().find(|s| s.doc_type == "invoice").unwrap();
    let credit_series = all_series.iter().find(|s| s.doc_type == "credit_note").unwrap();

    // Sąskaita 1000 € 2026 m.
    let draft = save_draft(
        &mut conn,
        &SaveDraftRequest {
            id: None,
            seller_profile_id: seller.id.clone(),
            client_id: client.id.clone(),
            series_id: Some(inv_series.id.clone()),
            issue_date: "2026-11-15".into(),
            service_date: "2026-11-15".into(),
            due_date: "2026-11-30".into(),
            notes: None,
            payment_terms: None,
            items: vec![InvoiceItemInput {
                id: None,
                description: "Konsultacijos".into(),
                unit: "val.".into(),
                quantity_micros: 10_000_000,
                unit_price_cents: 10_000, // 1000.00 €
            }],
        },
    )
    .unwrap();
    let issued = issue_invoice(&mut conn, &draft.invoice.id, &inv_series.id).unwrap();

    // Apmokėjimas 1000 € 2026-12-01
    record_payment(
        &mut conn,
        &RecordPaymentRequest {
            invoice_id: issued.invoice.id.clone(),
            amount_cents: 100_000,
            payment_date: "2026-12-01".into(),
            payment_method: "bank_transfer".into(),
            reference_number: None,
            notes: None,
        },
    )
    .unwrap();

    // Kreditinė sąskaita 200 € 2027-01-10
    create_credit_note(
        &mut conn,
        &CreateCreditNoteRequest {
            original_invoice_id: issued.invoice.id.clone(),
            series_id: credit_series.id.clone(),
            issue_date: "2027-01-10".into(),
            reason: "Klaidų ištaisymas kitais metais".into(),
            items: vec![InvoiceItemInput {
                id: None,
                description: "Koreguota paslauga".into(),
                unit: "val.".into(),
                quantity_micros: 2_000_000,
                unit_price_cents: 10_000, // 200.00 €
            }],
        },
    )
    .unwrap();

    // Grąžinimas -200 € 2027-01-15
    record_payment(
        &mut conn,
        &RecordPaymentRequest {
            invoice_id: issued.invoice.id.clone(),
            amount_cents: -20_000,
            payment_date: "2027-01-15".into(),
            payment_method: "bank_transfer".into(),
            reference_number: None,
            notes: Some("Grąžinimas kitais metais".into()),
        },
    )
    .unwrap();

    // 2026 m. pajamos = 1000 € (100 000 ct)
    assert_eq!(
        get_tax_year_income_cents(&conn, Some(&seller.id), 2026).unwrap(),
        100_000
    );
    let report_2026 = get_report_summary(&conn, Some(&seller.id), "2026-01-01", "2026-12-31").unwrap();
    assert_eq!(report_2026.tax_year_revenue_cents, 100_000);

    // 2027 m. pajamos = -200 € (-20 000 ct)
    assert_eq!(
        get_tax_year_income_cents(&conn, Some(&seller.id), 2027).unwrap(),
        -20_000
    );
    let report_2027 = get_report_summary(&conn, Some(&seller.id), "2027-01-01", "2027-12-31").unwrap();
    assert_eq!(report_2027.tax_year_revenue_cents, -20_000);
}
