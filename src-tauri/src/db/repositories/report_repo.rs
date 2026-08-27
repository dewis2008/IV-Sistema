use crate::domain::contracts::{
    DashboardSummary, Invoice, MonthlyRevenuePoint, ReportSummary, TopClientReportEntry,
};
use crate::domain::payment::derive_payment_status;
use crate::domain::reports::calculate_aging_buckets;
use crate::error::AppError;
use chrono::{Datelike, Local, NaiveDate};
use rusqlite::{params, Connection, Row};

pub fn get_tax_year_income_cents(
    conn: &Connection,
    seller_id: Option<&str>,
    tax_year: i32,
) -> Result<i64, AppError> {
    let tax_year_start = format!("{tax_year}-01-01");
    let tax_year_end = format!("{tax_year}-12-31");
    let seller_clause = seller_id.is_some().then_some("AND i.seller_profile_id = ?3").unwrap_or("");
    let sql = format!(
        "SELECT COALESCE(SUM(income_cents), 0) FROM (
             SELECT p.amount_cents AS income_cents
             FROM payments p
             JOIN invoices i ON i.id = p.invoice_id
             JOIN seller_profiles s ON s.id = i.seller_profile_id
             WHERE i.status = 'issued' AND s.income_recognition = 'cash'
               AND p.payment_date >= ?1 AND p.payment_date <= ?2 {seller_clause}
             UNION ALL
             SELECT i.total_cents AS income_cents
             FROM invoices i
             JOIN seller_profiles s ON s.id = i.seller_profile_id
             WHERE i.status = 'issued' AND s.income_recognition = 'accrual'
               AND i.service_date >= ?1 AND i.service_date <= ?2 {seller_clause}
         )"
    );

    if let Some(sid) = seller_id {
        Ok(conn.query_row(&sql, params![tax_year_start, tax_year_end, sid], |row| row.get(0))?)
    } else {
        Ok(conn.query_row(&sql, params![tax_year_start, tax_year_end], |row| row.get(0))?)
    }
}


fn map_invoice_row(row: &Row, today: NaiveDate) -> Result<Invoice, rusqlite::Error> {
    let kind: String = row.get(4)?;
    let total_cents: i64 = row.get(13)?;
    let due_date: String = row.get(11)?;
    let paid_cents: i64 = row.get(25)?;
    let credited_cents: i64 = row.get(26)?;
    let status: String = row.get(5)?;

    let payment_status = derive_payment_status(
        &kind,
        total_cents,
        paid_cents,
        credited_cents,
        &due_date,
        today,
    );

    Ok(Invoice {
        id: row.get(0)?,
        seller_profile_id: row.get(1)?,
        client_id: row.get(2)?,
        series_id: row.get(3)?,
        kind,
        status,
        series: row.get(6)?,
        number: row.get(7)?,
        full_number: row.get(8)?,
        issue_date: row.get(9)?,
        service_date: row.get(10)?,
        due_date,
        subtotal_cents: row.get(12)?,
        total_cents,
        paid_cents,
        credited_cents,
        payment_status,
        notes: row.get(14)?,
        payment_terms: row.get(15)?,
        currency: row.get(16)?,
        original_invoice_id: row.get(17)?,
        seller_snapshot_json: row.get(18)?,
        client_snapshot_json: row.get(19)?,
        canonical_hash: row.get(20)?,
        generator_version: row.get(21)?,
        created_at: row.get(22)?,
        updated_at: row.get(23)?,
        issued_at: row.get(24)?,
    })
}

pub fn get_dashboard_summary(
    conn: &Connection,
    seller_id: Option<&str>,
) -> Result<DashboardSummary, AppError> {
    let now = Local::now();
    let today = now.date_naive();
    let current_month_prefix = format!("{:04}-{:02}", now.year(), now.month());
    let clean_seller_id = seller_id.filter(|s| !s.trim().is_empty());

    let (invoices, collected_month_cents) = if let Some(sid) = clean_seller_id {
        let mut stmt = conn.prepare(
            "SELECT i.id, i.seller_profile_id, i.client_id, i.series_id, i.kind, i.status,
                    i.series, i.number, i.full_number, i.issue_date, i.service_date, i.due_date,
                    i.subtotal_cents, i.total_cents, i.notes, i.payment_terms,
                    i.currency, i.original_invoice_id, i.seller_snapshot_json, i.client_snapshot_json,
                    i.canonical_hash, i.generator_version, i.created_at,
                    i.updated_at, i.issued_at,
                    COALESCE((SELECT SUM(amount_cents) FROM payments WHERE invoice_id = i.id), 0) AS paid_cents,
                    COALESCE((
                        SELECT -SUM(credit.total_cents)
                        FROM invoices credit
                        WHERE credit.original_invoice_id = i.id
                          AND credit.kind = 'credit_note'
                          AND credit.status = 'issued'
                    ), 0) AS credited_cents
             FROM invoices i
             WHERE i.status = 'issued' AND i.seller_profile_id = ?1
             ORDER BY i.issue_date DESC, i.created_at DESC",
        )?;
        let invs = stmt
            .query_map(params![sid], |row| map_invoice_row(row, today))?
            .collect::<Result<Vec<_>, _>>()?;

        let mut pay_stmt = conn.prepare(
            "SELECT COALESCE(SUM(p.amount_cents), 0)
             FROM payments p
             JOIN invoices i ON p.invoice_id = i.id
             WHERE p.payment_date LIKE ?1 AND i.seller_profile_id = ?2",
        )?;
        let collected: i64 = pay_stmt.query_row(params![format!("{}%", current_month_prefix), sid], |row| row.get(0))?;

        (invs, collected)
    } else {
        let mut stmt = conn.prepare(
            "SELECT i.id, i.seller_profile_id, i.client_id, i.series_id, i.kind, i.status,
                    i.series, i.number, i.full_number, i.issue_date, i.service_date, i.due_date,
                    i.subtotal_cents, i.total_cents, i.notes, i.payment_terms,
                    i.currency, i.original_invoice_id, i.seller_snapshot_json, i.client_snapshot_json,
                    i.canonical_hash, i.generator_version, i.created_at,
                    i.updated_at, i.issued_at,
                    COALESCE((SELECT SUM(amount_cents) FROM payments WHERE invoice_id = i.id), 0) AS paid_cents,
                    COALESCE((
                        SELECT -SUM(credit.total_cents)
                        FROM invoices credit
                        WHERE credit.original_invoice_id = i.id
                          AND credit.kind = 'credit_note'
                          AND credit.status = 'issued'
                    ), 0) AS credited_cents
             FROM invoices i
             WHERE i.status = 'issued'
             ORDER BY i.issue_date DESC, i.created_at DESC",
        )?;
        let invs = stmt
            .query_map([], |row| map_invoice_row(row, today))?
            .collect::<Result<Vec<_>, _>>()?;

        let mut pay_stmt = conn.prepare(
            "SELECT COALESCE(SUM(p.amount_cents), 0)
             FROM payments p
             JOIN invoices i ON p.invoice_id = i.id
             WHERE p.payment_date LIKE ?1",
        )?;
        let collected: i64 = pay_stmt.query_row(params![format!("{}%", current_month_prefix)], |row| row.get(0))?;

        (invs, collected)
    };

    let mut total_revenue_cents: i64 = 0;
    let tax_year_revenue_cents = get_tax_year_income_cents(conn, clean_seller_id, now.year())?;
    let mut current_month_revenue_cents: i64 = 0;
    let mut outstanding_cents: i64 = 0;
    let mut overdue_cents: i64 = 0;
    let mut overdue_count: i64 = 0;

    for inv in &invoices {
        total_revenue_cents += inv.total_cents;

        if inv.issue_date.starts_with(&current_month_prefix) {
            current_month_revenue_cents += inv.total_cents;
        }

        if inv.kind != "credit_note" {
            let left = inv.total_cents - inv.paid_cents - inv.credited_cents;
            if left > 0 {
                outstanding_cents += left;
                if inv.payment_status == "overdue" {
                    overdue_cents += left;
                    overdue_count += 1;
                }
            }
        }
    }

    let recent_invoices = invoices.into_iter().take(10).collect();

    Ok(DashboardSummary {
        total_revenue_cents,
        tax_year_revenue_cents,
        current_month_revenue_cents,
        collected_month_cents,
        outstanding_cents,
        overdue_cents,
        overdue_count,
        total_invoices_count: count_all_invoices(conn, seller_id)?,
        recent_invoices,
    })
}

fn count_all_invoices(conn: &Connection, seller_id: Option<&str>) -> Result<i64, AppError> {
    if let Some(sid) = seller_id.filter(|s| !s.trim().is_empty()) {
        let mut stmt = conn.prepare("SELECT COUNT(*) FROM invoices WHERE seller_profile_id = ?1")?;
        let count: i64 = stmt.query_row(params![sid], |row| row.get(0))?;
        Ok(count)
    } else {
        let mut stmt = conn.prepare("SELECT COUNT(*) FROM invoices")?;
        let count: i64 = stmt.query_row([], |row| row.get(0))?;
        Ok(count)
    }
}

pub fn get_report_summary(
    conn: &Connection,
    seller_id: Option<&str>,
    date_from: &str,
    date_to: &str,
) -> Result<ReportSummary, AppError> {
    let clean_seller_id = seller_id.filter(|s| !s.trim().is_empty());
    let tax_year = NaiveDate::parse_from_str(date_from, "%Y-%m-%d")
        .map(|d| d.year())
        .unwrap_or(2026);
    let tax_year_revenue_cents = get_tax_year_income_cents(conn, clean_seller_id, tax_year)?;

    // 1. Mėnesinė pajamų ir surinktų sumų suvestinė
    let (monthly_raw, top_clients) = if let Some(sid) = clean_seller_id {
        let mut monthly_stmt = conn.prepare(
            "WITH invoice_months AS (
                SELECT substr(i.issue_date, 1, 7) AS month,
                       SUM(i.subtotal_cents) AS subtotal,
                       SUM(i.total_cents) AS total,
                       COUNT(*) AS cnt
                FROM invoices i
                WHERE i.status = 'issued' AND i.issue_date >= ?1 AND i.issue_date <= ?2 AND i.seller_profile_id = ?3
                GROUP BY month
             ), payment_months AS (
                SELECT substr(p.payment_date, 1, 7) AS month,
                       SUM(p.amount_cents) AS collected
                FROM payments p
                JOIN invoices i ON p.invoice_id = i.id
                WHERE p.payment_date >= ?1 AND p.payment_date <= ?2 AND i.seller_profile_id = ?3
                GROUP BY month
             ), months AS (
                SELECT month FROM invoice_months
                UNION
                SELECT month FROM payment_months
             )
             SELECT months.month,
                    COALESCE(invoice_months.subtotal, 0),
                    COALESCE(invoice_months.total, 0),
                    COALESCE(payment_months.collected, 0),
                    COALESCE(invoice_months.cnt, 0)
             FROM months
             LEFT JOIN invoice_months ON invoice_months.month = months.month
             LEFT JOIN payment_months ON payment_months.month = months.month
             ORDER BY months.month ASC",
        )?;
        let m_rows = monthly_stmt.query_map(params![date_from, date_to, sid], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, i64>(3)?,
                row.get::<_, i64>(4)?,
            ))
        })?.collect::<Result<Vec<_>, _>>()?;

        let mut top_stmt = conn.prepare(
            "SELECT c.id, c.name,
                    SUM(i.total_cents) AS total,
                    COALESCE((SELECT SUM(p.amount_cents) FROM payments p JOIN invoices i2 ON p.invoice_id = i2.id WHERE i2.client_id = c.id AND i2.seller_profile_id = ?3 AND p.payment_date >= ?1 AND p.payment_date <= ?2), 0) AS paid,
                    COUNT(i.id) AS cnt
             FROM invoices i
             JOIN clients c ON i.client_id = c.id
             WHERE i.status = 'issued' AND i.issue_date >= ?1 AND i.issue_date <= ?2 AND i.seller_profile_id = ?3
             GROUP BY c.id, c.name
             ORDER BY total DESC
             LIMIT 10",
        )?;
        let t_rows = top_stmt.query_map(params![date_from, date_to, sid], |row| {
            Ok(TopClientReportEntry {
                client_id: row.get(0)?,
                client_name: row.get(1)?,
                total_cents: row.get(2)?,
                paid_cents: row.get(3)?,
                invoice_count: row.get(4)?,
            })
        })?.collect::<Result<Vec<_>, _>>()?;

        (m_rows, t_rows)
    } else {
        let mut monthly_stmt = conn.prepare(
            "WITH invoice_months AS (
                SELECT substr(i.issue_date, 1, 7) AS month,
                       SUM(i.subtotal_cents) AS subtotal,
                       SUM(i.total_cents) AS total,
                       COUNT(*) AS cnt
                FROM invoices i
                WHERE i.status = 'issued' AND i.issue_date >= ?1 AND i.issue_date <= ?2
                GROUP BY month
             ), payment_months AS (
                SELECT substr(p.payment_date, 1, 7) AS month,
                       SUM(p.amount_cents) AS collected
                FROM payments p
                JOIN invoices i ON p.invoice_id = i.id
                WHERE p.payment_date >= ?1 AND p.payment_date <= ?2
                GROUP BY month
             ), months AS (
                SELECT month FROM invoice_months
                UNION
                SELECT month FROM payment_months
             )
             SELECT months.month,
                    COALESCE(invoice_months.subtotal, 0),
                    COALESCE(invoice_months.total, 0),
                    COALESCE(payment_months.collected, 0),
                    COALESCE(invoice_months.cnt, 0)
             FROM months
             LEFT JOIN invoice_months ON invoice_months.month = months.month
             LEFT JOIN payment_months ON payment_months.month = months.month
             ORDER BY months.month ASC",
        )?;
        let m_rows = monthly_stmt.query_map(params![date_from, date_to], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, i64>(3)?,
                row.get::<_, i64>(4)?,
            ))
        })?.collect::<Result<Vec<_>, _>>()?;

        let mut top_stmt = conn.prepare(
            "SELECT c.id, c.name,
                    SUM(i.total_cents) AS total,
                    COALESCE((SELECT SUM(p.amount_cents) FROM payments p JOIN invoices i2 ON p.invoice_id = i2.id WHERE i2.client_id = c.id AND p.payment_date >= ?1 AND p.payment_date <= ?2), 0) AS paid,
                    COUNT(i.id) AS cnt
             FROM invoices i
             JOIN clients c ON i.client_id = c.id
             WHERE i.status = 'issued' AND i.issue_date >= ?1 AND i.issue_date <= ?2
             GROUP BY c.id, c.name
             ORDER BY total DESC
             LIMIT 10",
        )?;
        let t_rows = top_stmt.query_map(params![date_from, date_to], |row| {
            Ok(TopClientReportEntry {
                client_id: row.get(0)?,
                client_name: row.get(1)?,
                total_cents: row.get(2)?,
                paid_cents: row.get(3)?,
                invoice_count: row.get(4)?,
            })
        })?.collect::<Result<Vec<_>, _>>()?;

        (m_rows, t_rows)
    };

    let mut monthly_breakdown = Vec::new();
    for (month, subtotal_cents, total_cents, collected_cents, count) in monthly_raw {
        monthly_breakdown.push(MonthlyRevenuePoint {
            month,
            subtotal_cents,
            total_cents,
            collected_cents,
            count,
        });
    }

    // 2. Aging analizė
    let all_issued = crate::db::repositories::invoice_repo::list_invoices(
        conn,
        &crate::domain::contracts::InvoiceFilterQuery {
            seller_profile_id: clean_seller_id.map(|s| s.to_string()),
            client_id: None,
            status: Some("issued".into()),
            payment_status: None,
            kind: None,
            date_from: None,
            date_to: None,
            search: None,
            sort_by: None,
            sort_direction: None,
            page: Some(1),
            page_size: Some(1_000_000),
        },
    )?;
    let today = Local::now().date_naive();
    let aging = calculate_aging_buckets(&all_issued.invoices, today);

    Ok(ReportSummary {
        date_from: date_from.to_string(),
        date_to: date_to.to_string(),
        tax_year_revenue_cents,
        monthly_breakdown,
        top_clients,
        aging,
    })
}
