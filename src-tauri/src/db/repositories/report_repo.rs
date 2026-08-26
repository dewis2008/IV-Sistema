use crate::domain::contracts::{
    DashboardSummary, Invoice, MonthlyRevenuePoint, ReportSummary, TopClientReportEntry,
    VatReportEntry,
};
use crate::domain::payment::derive_payment_status;
use crate::domain::reports::calculate_aging_buckets;
use crate::error::AppError;
use chrono::{Datelike, Local, NaiveDate};
use rusqlite::{params, Connection, Row};

fn map_invoice_row(row: &Row, today: NaiveDate) -> Result<Invoice, rusqlite::Error> {
    let kind: String = row.get(4)?;
    let total_cents: i64 = row.get(14)?;
    let due_date: String = row.get(11)?;
    let paid_cents: i64 = row.get(27)?;
    let status: String = row.get(5)?;

    let payment_status = derive_payment_status(&kind, total_cents, paid_cents, &due_date, today);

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
        tax_cents: row.get(13)?,
        total_cents,
        paid_cents,
        payment_status,
        notes: row.get(15)?,
        payment_terms: row.get(16)?,
        currency: row.get(17)?,
        original_invoice_id: row.get(18)?,
        seller_snapshot_json: row.get(19)?,
        client_snapshot_json: row.get(20)?,
        tax_snapshot_json: row.get(21)?,
        canonical_hash: row.get(22)?,
        generator_version: row.get(23)?,
        created_at: row.get(24)?,
        updated_at: row.get(25)?,
        issued_at: row.get(26)?,
    })
}

fn map_vat_row(row: &Row) -> Result<VatReportEntry, rusqlite::Error> {
    let rate_bp: i64 = row.get(0)?;
    let scheme_code = match rate_bp {
        2100 => "STANDARD_21".to_string(),
        900 => "REDUCED_9".to_string(),
        500 => "REDUCED_5".to_string(),
        0 => "ZERO_0".to_string(),
        _ => format!("CUSTOM_{}", rate_bp),
    };
    Ok(VatReportEntry {
        rate_basis_points: rate_bp,
        scheme_code,
        net_amount_cents: row.get(1)?,
        tax_amount_cents: row.get(2)?,
        gross_amount_cents: row.get(3)?,
    })
}

pub fn get_dashboard_summary(
    conn: &Connection,
    seller_id: Option<&str>,
) -> Result<DashboardSummary, AppError> {
    let now = Local::now();
    let today = now.date_naive();
    let current_month_prefix = format!("{:04}-{:02}", now.year(), now.month());

    let (invoices, collected_month_cents) = if let Some(sid) = seller_id.filter(|s| !s.trim().is_empty()) {
        let mut stmt = conn.prepare(
            "SELECT i.id, i.seller_profile_id, i.client_id, i.series_id, i.kind, i.status,
                    i.series, i.number, i.full_number, i.issue_date, i.service_date, i.due_date,
                    i.subtotal_cents, i.tax_cents, i.total_cents, i.notes, i.payment_terms,
                    i.currency, i.original_invoice_id, i.seller_snapshot_json, i.client_snapshot_json,
                    i.tax_snapshot_json, i.canonical_hash, i.generator_version, i.created_at,
                    i.updated_at, i.issued_at,
                    COALESCE((SELECT SUM(amount_cents) FROM payments WHERE invoice_id = i.id), 0) AS paid_cents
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
                    i.subtotal_cents, i.tax_cents, i.total_cents, i.notes, i.payment_terms,
                    i.currency, i.original_invoice_id, i.seller_snapshot_json, i.client_snapshot_json,
                    i.tax_snapshot_json, i.canonical_hash, i.generator_version, i.created_at,
                    i.updated_at, i.issued_at,
                    COALESCE((SELECT SUM(amount_cents) FROM payments WHERE invoice_id = i.id), 0) AS paid_cents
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
            let left = inv.total_cents - inv.paid_cents;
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

    // 1. Mėnesinė pajamų ir surinktų sumų suvestinė
    let (monthly_raw, vat_breakdown, top_clients) = if let Some(sid) = clean_seller_id {
        let mut monthly_stmt = conn.prepare(
            "SELECT substr(i.issue_date, 1, 7) AS month,
                    SUM(i.subtotal_cents) AS subtotal,
                    SUM(i.tax_cents) AS tax,
                    SUM(i.total_cents) AS total,
                    COUNT(*) AS cnt
             FROM invoices i
             WHERE i.status = 'issued' AND i.issue_date >= ?1 AND i.issue_date <= ?2 AND i.seller_profile_id = ?3
             GROUP BY month
             ORDER BY month ASC",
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

        let mut vat_stmt = conn.prepare(
            "SELECT it.tax_rate_basis_points,
                    SUM(it.subtotal_cents) AS net,
                    SUM(it.tax_cents) AS vat,
                    SUM(it.total_cents) AS gross
             FROM invoice_items it
             JOIN invoices i ON it.invoice_id = i.id
             WHERE i.status = 'issued' AND i.issue_date >= ?1 AND i.issue_date <= ?2 AND i.seller_profile_id = ?3
             GROUP BY it.tax_rate_basis_points
             ORDER BY it.tax_rate_basis_points DESC",
        )?;
        let v_rows = vat_stmt.query_map(params![date_from, date_to, sid], map_vat_row)?.collect::<Result<Vec<_>, _>>()?;

        let mut top_stmt = conn.prepare(
            "SELECT c.id, c.name,
                    SUM(i.total_cents) AS total,
                    COALESCE((SELECT SUM(p.amount_cents) FROM payments p JOIN invoices i2 ON p.invoice_id = i2.id WHERE i2.client_id = c.id AND i2.seller_profile_id = ?3), 0) AS paid,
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

        (m_rows, v_rows, t_rows)
    } else {
        let mut monthly_stmt = conn.prepare(
            "SELECT substr(i.issue_date, 1, 7) AS month,
                    SUM(i.subtotal_cents) AS subtotal,
                    SUM(i.tax_cents) AS tax,
                    SUM(i.total_cents) AS total,
                    COUNT(*) AS cnt
             FROM invoices i
             WHERE i.status = 'issued' AND i.issue_date >= ?1 AND i.issue_date <= ?2
             GROUP BY month
             ORDER BY month ASC",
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

        let mut vat_stmt = conn.prepare(
            "SELECT it.tax_rate_basis_points,
                    SUM(it.subtotal_cents) AS net,
                    SUM(it.tax_cents) AS vat,
                    SUM(it.total_cents) AS gross
             FROM invoice_items it
             JOIN invoices i ON it.invoice_id = i.id
             WHERE i.status = 'issued' AND i.issue_date >= ?1 AND i.issue_date <= ?2
             GROUP BY it.tax_rate_basis_points
             ORDER BY it.tax_rate_basis_points DESC",
        )?;
        let v_rows = vat_stmt.query_map(params![date_from, date_to], map_vat_row)?.collect::<Result<Vec<_>, _>>()?;

        let mut top_stmt = conn.prepare(
            "SELECT c.id, c.name,
                    SUM(i.total_cents) AS total,
                    COALESCE((SELECT SUM(p.amount_cents) FROM payments p JOIN invoices i2 ON p.invoice_id = i2.id WHERE i2.client_id = c.id), 0) AS paid,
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

        (m_rows, v_rows, t_rows)
    };

    let mut monthly_breakdown = Vec::new();
    for (month, subtotal_cents, tax_cents, total_cents, count) in monthly_raw {
        let collected_cents: i64 = if let Some(sid) = clean_seller_id {
            let mut pay_stmt = conn.prepare(
                "SELECT COALESCE(SUM(p.amount_cents), 0)
                 FROM payments p
                 JOIN invoices i ON p.invoice_id = i.id
                 WHERE p.payment_date LIKE ?1 AND i.seller_profile_id = ?2",
            )?;
            pay_stmt.query_row(params![format!("{}%", month), sid], |row| row.get(0))?
        } else {
            let mut pay_stmt = conn.prepare(
                "SELECT COALESCE(SUM(p.amount_cents), 0)
                 FROM payments p
                 JOIN invoices i ON p.invoice_id = i.id
                 WHERE p.payment_date LIKE ?1",
            )?;
            pay_stmt.query_row(params![format!("{}%", month)], |row| row.get(0))?
        };

        monthly_breakdown.push(MonthlyRevenuePoint {
            month,
            subtotal_cents,
            tax_cents,
            total_cents,
            collected_cents,
            count,
        });
    }

    // 4. Aging analizė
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
        monthly_breakdown,
        vat_breakdown,
        top_clients,
        aging,
    })
}
