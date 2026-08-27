use iv_sistema_lib::db::connection::open_in_memory;
use iv_sistema_lib::db::migrations::run_migrations;
use iv_sistema_lib::db::repositories::report_repo::{get_dashboard_summary, get_report_summary};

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
    assert_eq!(cash_report.tax_year_revenue_cents, 0);

    conn.execute("UPDATE seller_profiles SET income_recognition = 'accrual' WHERE id = 'seller'", []).unwrap();
    let accrual_dashboard = get_dashboard_summary(&conn, Some("seller")).unwrap();
    let accrual_report = get_report_summary(&conn, Some("seller"), "2026-01-01", "2026-12-31").unwrap();
    assert_eq!(accrual_dashboard.tax_year_revenue_cents, 4000000);
    assert_eq!(accrual_report.tax_year_revenue_cents, 4000000);
}
