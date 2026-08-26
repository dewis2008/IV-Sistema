use crate::db::repositories::client_repo::get_client_by_id;
use crate::db::repositories::seller_repo::get_seller_by_id;
use crate::domain::contracts::{
    Client, CreateCreditNoteRequest, Invoice, InvoiceDetail, InvoiceFilterQuery, InvoiceItem,
    InvoiceItemInput, InvoiceListResponse, SaveDraftRequest, SellerProfile,
};
use crate::domain::credit_note::validate_credit_note_creation;
use crate::domain::invoice::{compute_canonical_hash, validate_for_issue, GENERATOR_VERSION};
use crate::domain::money::{calculate_document_totals, calculate_line};
use crate::domain::numbering::format_invoice_number;
use crate::domain::payment::derive_payment_status;
use crate::error::AppError;
use chrono::Local;
use rusqlite::{params, Connection};
use uuid::Uuid;

pub fn list_invoices(
    conn: &Connection,
    query: &InvoiceFilterQuery,
) -> Result<InvoiceListResponse, AppError> {
    let mut where_clauses = Vec::new();
    let mut params_vec: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    let today_str = Local::now().date_naive().format("%Y-%m-%d").to_string();
    params_vec.push(Box::new(today_str));
    let today_idx = params_vec.len();

    if let Some(ref s_id) = query.seller_profile_id {
        if !s_id.is_empty() {
            params_vec.push(Box::new(s_id.clone()));
            where_clauses.push(format!("seller_profile_id = ?{}", params_vec.len()));
        }
    }

    if let Some(ref c_id) = query.client_id {
        if !c_id.is_empty() {
            params_vec.push(Box::new(c_id.clone()));
            where_clauses.push(format!("client_id = ?{}", params_vec.len()));
        }
    }

    if let Some(ref status) = query.status {
        if status != "all" && !status.is_empty() {
            params_vec.push(Box::new(status.clone()));
            where_clauses.push(format!("status = ?{}", params_vec.len()));
        }
    }

    if let Some(ref kind) = query.kind {
        if kind != "all" && !kind.is_empty() {
            params_vec.push(Box::new(kind.clone()));
            where_clauses.push(format!("kind = ?{}", params_vec.len()));
        }
    }

    if let Some(ref d_from) = query.date_from {
        if !d_from.is_empty() {
            params_vec.push(Box::new(d_from.clone()));
            where_clauses.push(format!("issue_date >= ?{}", params_vec.len()));
        }
    }

    if let Some(ref d_to) = query.date_to {
        if !d_to.is_empty() {
            params_vec.push(Box::new(d_to.clone()));
            where_clauses.push(format!("issue_date <= ?{}", params_vec.len()));
        }
    }

    if let Some(ref search) = query.search {
        let trimmed = search.trim();
        if !trimmed.is_empty() {
            let pattern = format!("%{}%", trimmed);
            params_vec.push(Box::new(pattern.clone()));
            let p1 = params_vec.len();
            params_vec.push(Box::new(pattern));
            let p2 = params_vec.len();
            where_clauses.push(format!(
                "(full_number LIKE ?{} OR client_name LIKE ?{})",
                p1, p2
            ));
        }
    }

    if let Some(ref ps) = query.payment_status {
        if ps != "all" && !ps.is_empty() {
            params_vec.push(Box::new(ps.clone()));
            where_clauses.push(format!("payment_status = ?{}", params_vec.len()));
        }
    }

    let where_sql = if where_clauses.is_empty() {
        "".to_string()
    } else {
        format!("WHERE {}", where_clauses.join(" AND "))
    };

    let sort_col = match query.sort_by.as_deref() {
        Some("issue_date") => "issue_date",
        Some("full_number") => "full_number",
        Some("total_cents") => "total_cents",
        Some("due_date") => "due_date",
        _ => "created_at",
    };
    let sort_dir = match query.sort_direction.as_deref() {
        Some("asc") => "ASC",
        _ => "DESC",
    };

    let base_cte = format!(
        "WITH enriched_invoices AS (
            SELECT i.id, i.seller_profile_id, i.client_id, i.series_id, i.kind, i.status,
                   i.series, i.number, i.full_number, i.issue_date, i.service_date, i.due_date,
                   i.subtotal_cents, i.tax_cents, i.total_cents, i.notes, i.payment_terms,
                   i.currency, i.original_invoice_id, i.seller_snapshot_json, i.client_snapshot_json,
                   i.tax_snapshot_json, i.canonical_hash, i.generator_version, i.created_at,
                   i.updated_at, i.issued_at,
                   c.name AS client_name,
                   COALESCE((SELECT SUM(amount_cents) FROM payments WHERE invoice_id = i.id), 0) AS paid_cents,
                   CASE
                       WHEN i.kind = 'credit_note' THEN 'credited'
                       WHEN i.status = 'draft' THEN 'unpaid'
                       WHEN (COALESCE((SELECT SUM(amount_cents) FROM payments WHERE invoice_id = i.id), 0) >= i.total_cents AND i.total_cents > 0) THEN 'paid'
                       WHEN i.due_date < ?{today_idx} THEN 'overdue'
                       WHEN (COALESCE((SELECT SUM(amount_cents) FROM payments WHERE invoice_id = i.id), 0) > 0) THEN 'partial'
                       ELSE 'unpaid'
                   END AS payment_status
            FROM invoices i
            JOIN clients c ON i.client_id = c.id
        )"
    );

    let count_sql = format!(
        "{}
         SELECT COUNT(*) FROM enriched_invoices
         {}",
        base_cte, where_sql
    );

    let mut count_stmt = conn.prepare(&count_sql)?;
    let rusqlite_params: Vec<&dyn rusqlite::ToSql> =
        params_vec.iter().map(|p| p.as_ref()).collect();
    let total_count: i64 = count_stmt.query_row(&rusqlite_params[..], |row| row.get(0))?;
    drop(count_stmt);

    let page = query.page.unwrap_or(1).max(1);
    let page_size = query.page_size.unwrap_or(50).clamp(1, 1_000_000);
    let offset = (page - 1) * page_size;

    let list_sql = format!(
        "{}
         SELECT id, seller_profile_id, client_id, series_id, kind, status,
                series, number, full_number, issue_date, service_date, due_date,
                subtotal_cents, tax_cents, total_cents, notes, payment_terms,
                currency, original_invoice_id, seller_snapshot_json, client_snapshot_json,
                tax_snapshot_json, canonical_hash, generator_version, created_at,
                updated_at, issued_at, paid_cents, payment_status
         FROM enriched_invoices
         {}
         ORDER BY {} {}
         LIMIT {} OFFSET {}",
        base_cte, where_sql, sort_col, sort_dir, page_size, offset
    );

    let mut list_stmt = conn.prepare(&list_sql)?;
    let invoices = list_stmt
        .query_map(&rusqlite_params[..], |row| {
            Ok(Invoice {
                id: row.get(0)?,
                seller_profile_id: row.get(1)?,
                client_id: row.get(2)?,
                series_id: row.get(3)?,
                kind: row.get(4)?,
                status: row.get(5)?,
                series: row.get(6)?,
                number: row.get(7)?,
                full_number: row.get(8)?,
                issue_date: row.get(9)?,
                service_date: row.get(10)?,
                due_date: row.get(11)?,
                subtotal_cents: row.get(12)?,
                tax_cents: row.get(13)?,
                total_cents: row.get(14)?,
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
                paid_cents: row.get(27)?,
                payment_status: row.get(28)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(InvoiceListResponse {
        invoices,
        total_count,
        page,
        page_size,
    })
}

pub fn get_invoice_by_id(conn: &Connection, id: &str) -> Result<Invoice, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, seller_profile_id, client_id, series_id, kind, status,
                series, number, full_number, issue_date, service_date, due_date,
                subtotal_cents, tax_cents, total_cents, notes, payment_terms,
                currency, original_invoice_id, seller_snapshot_json, client_snapshot_json,
                tax_snapshot_json, canonical_hash, generator_version, created_at,
                updated_at, issued_at,
                COALESCE((SELECT SUM(amount_cents) FROM payments WHERE invoice_id = invoices.id), 0) AS paid_cents
         FROM invoices
         WHERE id = ?1",
    )?;

    let today = Local::now().date_naive();

    let invoice = stmt
        .query_row(params![id], |row| {
            let kind: String = row.get(4)?;
            let total_cents: i64 = row.get(14)?;
            let due_date: String = row.get(11)?;
            let paid_cents: i64 = row.get(27)?;
            let status: String = row.get(5)?;

            let payment_status = if status == "draft" {
                "unpaid".to_string()
            } else {
                derive_payment_status(&kind, total_cents, paid_cents, &due_date, today)
            };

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
        })
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => {
                AppError::NotFound(format!("Sąskaita su ID {} nerasta", id))
            }
            other => AppError::Database(other),
        })?;

    Ok(invoice)
}

pub fn get_invoice_items(conn: &Connection, invoice_id: &str) -> Result<Vec<InvoiceItem>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, invoice_id, position, description, unit, quantity_micros,
                unit_price_cents, tax_rate_basis_points, subtotal_cents, tax_cents,
                total_cents, tax_profile_id
         FROM invoice_items
         WHERE invoice_id = ?1
         ORDER BY position ASC",
    )?;

    let items = stmt
        .query_map(params![invoice_id], |row| {
            Ok(InvoiceItem {
                id: row.get(0)?,
                invoice_id: row.get(1)?,
                position: row.get(2)?,
                description: row.get(3)?,
                unit: row.get(4)?,
                quantity_micros: row.get(5)?,
                unit_price_cents: row.get(6)?,
                tax_rate_basis_points: row.get(7)?,
                subtotal_cents: row.get(8)?,
                tax_cents: row.get(9)?,
                total_cents: row.get(10)?,
                tax_profile_id: row.get(11)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(items)
}

pub fn get_invoice_detail(conn: &Connection, id: &str) -> Result<InvoiceDetail, AppError> {
    let invoice = get_invoice_by_id(conn, id)?;
    let items = get_invoice_items(conn, id)?;
    let seller = invoice
        .seller_snapshot_json
        .as_deref()
        .and_then(|s| serde_json::from_str::<SellerProfile>(s).ok())
        .or_else(|| get_seller_by_id(conn, &invoice.seller_profile_id).ok());
    let client = invoice
        .client_snapshot_json
        .as_deref()
        .and_then(|s| serde_json::from_str::<Client>(s).ok())
        .or_else(|| get_client_by_id(conn, &invoice.client_id).ok());

    let original_invoice = if let Some(ref orig_id) = invoice.original_invoice_id {
        get_invoice_by_id(conn, orig_id).ok().map(Box::new)
    } else {
        None
    };

    let mut credit_notes = Vec::new();
    let mut credit_stmt = conn.prepare(
        "SELECT id FROM invoices WHERE original_invoice_id = ?1 AND status = 'issued'",
    )?;
    let credit_ids = credit_stmt
        .query_map(params![id], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    drop(credit_stmt);

    for c_id in credit_ids {
        if let Ok(c_inv) = get_invoice_by_id(conn, &c_id) {
            credit_notes.push(c_inv);
        }
    }

    let mut pay_stmt = conn.prepare(
        "SELECT id, invoice_id, amount_cents, payment_date, payment_method, reference_number, notes, reversal_of_payment_id, created_at
         FROM payments
         WHERE invoice_id = ?1
         ORDER BY payment_date ASC, created_at ASC",
    )?;
    let payments = pay_stmt
        .query_map(params![id], |row| {
            Ok(crate::domain::contracts::Payment {
                id: row.get(0)?,
                invoice_id: row.get(1)?,
                amount_cents: row.get(2)?,
                payment_date: row.get(3)?,
                payment_method: row.get(4)?,
                reference_number: row.get(5)?,
                notes: row.get(6)?,
                reversal_of_payment_id: row.get(7)?,
                created_at: row.get(8)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    drop(pay_stmt);

    Ok(InvoiceDetail {
        invoice,
        items,
        seller,
        client,
        credit_notes,
        payments,
        original_invoice,
    })
}

pub fn save_draft(conn: &mut Connection, req: &SaveDraftRequest) -> Result<InvoiceDetail, AppError> {
    let id = req.id.clone().unwrap_or_else(|| Uuid::new_v4().to_string());

    let existing_status: Option<String> = conn
        .query_row(
            "SELECT status FROM invoices WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )
        .ok();

    if let Some(status) = existing_status {
        if status == "issued" {
            return Err(AppError::ImmutableLock(
                "Išrašytos sąskaitos modifikuoti negalima!".into(),
            ));
        }
    }

    let mut calculated_lines = Vec::new();
    for item in &req.items {
        let calc = calculate_line(
            item.quantity_micros,
            item.unit_price_cents,
            item.tax_rate_basis_points,
        );
        calculated_lines.push(calc);
    }
    let totals = calculate_document_totals(&calculated_lines);

    let tx = conn.transaction()?;

    tx.execute(
        "INSERT INTO invoices (
            id, seller_profile_id, client_id, series_id, kind, status,
            issue_date, service_date, due_date, subtotal_cents, tax_cents, total_cents,
            notes, payment_terms, updated_at
         ) VALUES (?1, ?2, ?3, ?4, 'invoice', 'draft', ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
         ON CONFLICT(id) DO UPDATE SET
            seller_profile_id = excluded.seller_profile_id,
            client_id = excluded.client_id,
            series_id = excluded.series_id,
            issue_date = excluded.issue_date,
            service_date = excluded.service_date,
            due_date = excluded.due_date,
            subtotal_cents = excluded.subtotal_cents,
            tax_cents = excluded.tax_cents,
            total_cents = excluded.total_cents,
            notes = excluded.notes,
            payment_terms = excluded.payment_terms,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
        params![
            id,
            req.seller_profile_id,
            req.client_id,
            req.series_id,
            req.issue_date,
            req.service_date,
            req.due_date,
            totals.subtotal_cents,
            totals.tax_cents,
            totals.total_cents,
            req.notes,
            req.payment_terms
        ],
    )?;

    tx.execute("DELETE FROM invoice_items WHERE invoice_id = ?1", params![id])?;

    for (idx, (item, calc)) in req.items.iter().zip(calculated_lines.iter()).enumerate() {
        let item_id = item.id.clone().unwrap_or_else(|| Uuid::new_v4().to_string());
        tx.execute(
            "INSERT INTO invoice_items (
                id, invoice_id, position, description, unit, quantity_micros,
                unit_price_cents, tax_rate_basis_points, subtotal_cents, tax_cents, total_cents, tax_profile_id
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                item_id,
                id,
                (idx + 1) as i64,
                item.description,
                item.unit,
                calc.quantity_micros,
                calc.unit_price_cents,
                calc.tax_rate_basis_points,
                calc.subtotal_cents,
                calc.tax_cents,
                calc.total_cents,
                item.tax_profile_id
            ],
        )?;
    }

    tx.commit()?;

    get_invoice_detail(conn, &id)
}

pub fn delete_draft(conn: &Connection, id: &str) -> Result<(), AppError> {
    let status: String = conn
        .query_row(
            "SELECT status FROM invoices WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )
        .map_err(|_| AppError::NotFound("Sąskaita nerasta".into()))?;

    if status == "issued" {
        return Err(AppError::ImmutableLock(
            "Išrašytos sąskaitos trinti negalima!".into(),
        ));
    }

    conn.execute("DELETE FROM invoices WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn issue_invoice(
    conn: &mut Connection,
    invoice_id: &str,
    series_id: &str,
) -> Result<InvoiceDetail, AppError> {
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;

    let (seller_id, client_id, status, issue_date, service_date, due_date) = {
        let mut stmt = tx.prepare(
            "SELECT seller_profile_id, client_id, status, issue_date, service_date, due_date
             FROM invoices WHERE id = ?1",
        )?;
        stmt.query_row(params![invoice_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
            ))
        })
        .map_err(|_| AppError::NotFound("Sąskaita nerasta".into()))?
    };

    if status == "issued" {
        return Err(AppError::Conflict("Sąskaita jau yra išrašyta!".into()));
    }

    let seller = get_seller_by_id(&tx, &seller_id)?;
    let client = get_client_by_id(&tx, &client_id)?;

    let item_inputs: Vec<InvoiceItemInput> = {
        let mut items_stmt = tx.prepare(
            "SELECT id, description, unit, quantity_micros, unit_price_cents, tax_rate_basis_points, tax_profile_id
             FROM invoice_items WHERE invoice_id = ?1 ORDER BY position ASC",
        )?;
        let res = items_stmt
            .query_map(params![invoice_id], |row| {
                Ok(InvoiceItemInput {
                    id: Some(row.get(0)?),
                    description: row.get(1)?,
                    unit: row.get(2)?,
                    quantity_micros: row.get(3)?,
                    unit_price_cents: row.get(4)?,
                    tax_rate_basis_points: row.get(5)?,
                    tax_profile_id: row.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        res
    };

    validate_for_issue(
        &seller,
        &client,
        &item_inputs,
        &issue_date,
        &service_date,
        &due_date,
    )?;

    let (series_code, next_number, digit_count) = {
        let mut s_stmt = tx.prepare(
            "SELECT series, next_number, digit_count FROM document_series WHERE id = ?1 AND seller_profile_id = ?2 AND doc_type = 'invoice' AND is_active = 1",
        )?;
        s_stmt.query_row(params![series_id, seller_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
            ))
        })
        .map_err(|_| AppError::Validation("Dokumentų serija nerasta, yra neaktyvi arba netinkamo tipo sąskaitai".into()))?
    };

    let full_number = format_invoice_number(&series_code, next_number, digit_count);

    tx.execute(
        "UPDATE document_series SET next_number = next_number + 1 WHERE id = ?1",
        params![series_id],
    )?;

    let mut calculated_lines = Vec::new();
    let mut items_for_hash = Vec::new();
    for (idx, item) in item_inputs.iter().enumerate() {
        let calc = calculate_line(
            item.quantity_micros,
            item.unit_price_cents,
            item.tax_rate_basis_points,
        );
        calculated_lines.push(calc);
        items_for_hash.push(InvoiceItem {
            id: item.id.clone().unwrap_or_default(),
            invoice_id: invoice_id.to_string(),
            position: (idx + 1) as i64,
            description: item.description.clone(),
            unit: item.unit.clone(),
            quantity_micros: calc.quantity_micros,
            unit_price_cents: calc.unit_price_cents,
            tax_rate_basis_points: calc.tax_rate_basis_points,
            subtotal_cents: calc.subtotal_cents,
            tax_cents: calc.tax_cents,
            total_cents: calc.total_cents,
            tax_profile_id: item.tax_profile_id.clone(),
        });
    }
    let totals = calculate_document_totals(&calculated_lines);

    let seller_snapshot_json = serde_json::to_string(&seller)?;
    let client_snapshot_json = serde_json::to_string(&client)?;
    let tax_profiles = crate::db::repositories::tax_profile_repo::list_tax_profiles(&tx, &seller_id)?;
    let tax_snapshot_json = serde_json::to_string(&tax_profiles)?;

    let canonical_hash = compute_canonical_hash(
        &full_number,
        &issue_date,
        &seller_snapshot_json,
        &client_snapshot_json,
        &items_for_hash,
        totals.subtotal_cents,
        totals.tax_cents,
        totals.total_cents,
    );

    tx.execute(
        "UPDATE invoices SET
            series_id = ?1,
            series = ?2,
            number = ?3,
            full_number = ?4,
            status = 'issued',
            subtotal_cents = ?5,
            tax_cents = ?6,
            total_cents = ?7,
            seller_snapshot_json = ?8,
            client_snapshot_json = ?9,
            tax_snapshot_json = ?10,
            canonical_hash = ?11,
            generator_version = ?12,
            issued_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?13",
        params![
            series_id,
            series_code,
            next_number,
            full_number,
            totals.subtotal_cents,
            totals.tax_cents,
            totals.total_cents,
            seller_snapshot_json,
            client_snapshot_json,
            tax_snapshot_json,
            canonical_hash,
            GENERATOR_VERSION,
            invoice_id
        ],
    )?;

    let event_id = Uuid::new_v4().to_string();
    let payload = serde_json::json!({
        "full_number": full_number,
        "total_cents": totals.total_cents,
        "canonical_hash": canonical_hash
    });
    tx.execute(
        "INSERT INTO invoice_events (id, invoice_id, event_type, payload_json)
         VALUES (?1, ?2, 'issued', ?3)",
        params![event_id, invoice_id, payload.to_string()],
    )?;

    tx.commit()?;

    get_invoice_detail(conn, invoice_id)
}

pub fn create_credit_note(
    conn: &mut Connection,
    req: &CreateCreditNoteRequest,
) -> Result<InvoiceDetail, AppError> {
    let original = get_invoice_by_id(conn, &req.original_invoice_id)?;

    let existing_credit: i64 = {
        let mut sum_stmt = conn.prepare(
            "SELECT COALESCE(SUM(total_cents), 0) FROM invoices WHERE original_invoice_id = ?1 AND status = 'issued'",
        )?;
        sum_stmt.query_row(params![req.original_invoice_id], |row| row.get(0))?
    };

    let mut calculated_lines = Vec::new();
    for item in &req.items {
        let calc = calculate_line(
            item.quantity_micros,
            item.unit_price_cents,
            item.tax_rate_basis_points,
        );
        calculated_lines.push(crate::domain::money::LineCalculation {
            quantity_micros: calc.quantity_micros,
            unit_price_cents: calc.unit_price_cents,
            tax_rate_basis_points: calc.tax_rate_basis_points,
            subtotal_cents: -calc.subtotal_cents.abs(),
            tax_cents: -calc.tax_cents.abs(),
            total_cents: -calc.total_cents.abs(),
        });
    }
    let totals = calculate_document_totals(&calculated_lines);

    validate_credit_note_creation(&original, totals.total_cents, existing_credit.abs())?;

    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;

    let (series_code, next_number, digit_count) = {
        let mut s_stmt = tx.prepare(
            "SELECT series, next_number, digit_count FROM document_series WHERE id = ?1 AND seller_profile_id = ?2 AND doc_type = 'credit_note' AND is_active = 1",
        )?;
        s_stmt.query_row(params![req.series_id, original.seller_profile_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
            ))
        })
        .map_err(|_| AppError::Validation("Kreditinių sąskaitų serija nerasta, yra neaktyvi arba netinkamo tipo".into()))?
    };

    let full_number = format_invoice_number(&series_code, next_number, digit_count);

    tx.execute(
        "UPDATE document_series SET next_number = next_number + 1 WHERE id = ?1",
        params![req.series_id],
    )?;

    let credit_id = Uuid::new_v4().to_string();
    let notes = format!(
        "Kreditinė sąskaita sąskaitai {}. Priežastis: {}",
        original.full_number.as_deref().unwrap_or(""),
        req.reason
    );

    let seller = get_seller_by_id(&tx, &original.seller_profile_id)?;
    let client = get_client_by_id(&tx, &original.client_id)?;
    let seller_json = serde_json::to_string(&seller)?;
    let client_json = serde_json::to_string(&client)?;
    let tax_profiles = crate::db::repositories::tax_profile_repo::list_tax_profiles(&tx, &original.seller_profile_id)?;
    let tax_json = serde_json::to_string(&tax_profiles)?;

    let mut items_for_hash = Vec::new();
    let mut prepared_items = Vec::new();
    for (idx, (item, calc)) in req.items.iter().zip(calculated_lines.iter()).enumerate() {
        let item_id = Uuid::new_v4().to_string();
        let inv_item = InvoiceItem {
            id: item_id.clone(),
            invoice_id: credit_id.clone(),
            position: (idx + 1) as i64,
            description: item.description.clone(),
            unit: item.unit.clone(),
            quantity_micros: calc.quantity_micros,
            unit_price_cents: calc.unit_price_cents,
            tax_rate_basis_points: calc.tax_rate_basis_points,
            subtotal_cents: calc.subtotal_cents,
            tax_cents: calc.tax_cents,
            total_cents: calc.total_cents,
            tax_profile_id: item.tax_profile_id.clone(),
        };
        items_for_hash.push(inv_item);
        prepared_items.push((item_id, item, calc, (idx + 1) as i64));
    }

    let canonical_hash = compute_canonical_hash(
        &full_number,
        &req.issue_date,
        &seller_json,
        &client_json,
        &items_for_hash,
        totals.subtotal_cents,
        totals.tax_cents,
        totals.total_cents,
    );

    tx.execute(
        "INSERT INTO invoices (
            id, seller_profile_id, client_id, series_id, kind, status,
            series, number, full_number, issue_date, service_date, due_date,
            subtotal_cents, tax_cents, total_cents, notes, original_invoice_id,
            seller_snapshot_json, client_snapshot_json, tax_snapshot_json,
            canonical_hash, generator_version, issued_at
         ) VALUES (
            ?1, ?2, ?3, ?4, 'credit_note', 'issued',
            ?5, ?6, ?7, ?8, ?8, ?8,
            ?9, ?10, ?11, ?12, ?13,
            ?14, ?15, ?16,
            ?17, ?18, strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         )",
        params![
            credit_id,
            original.seller_profile_id,
            original.client_id,
            req.series_id,
            series_code,
            next_number,
            full_number,
            req.issue_date,
            totals.subtotal_cents,
            totals.tax_cents,
            totals.total_cents,
            notes,
            original.id,
            seller_json,
            client_json,
            tax_json,
            canonical_hash,
            GENERATOR_VERSION
        ],
    )?;

    for (item_id, item, calc, pos) in prepared_items {
        tx.execute(
            "INSERT INTO invoice_items (
                id, invoice_id, position, description, unit, quantity_micros,
                unit_price_cents, tax_rate_basis_points, subtotal_cents, tax_cents, total_cents, tax_profile_id
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                item_id,
                credit_id,
                pos,
                item.description,
                item.unit,
                calc.quantity_micros,
                calc.unit_price_cents,
                calc.tax_rate_basis_points,
                calc.subtotal_cents,
                calc.tax_cents,
                calc.total_cents,
                item.tax_profile_id
            ],
        )?;
    }

    let event_id = Uuid::new_v4().to_string();
    tx.execute(
        "INSERT INTO invoice_events (id, invoice_id, event_type, payload_json)
         VALUES (?1, ?2, 'credit_issued', ?3)",
        params![
            event_id,
            credit_id,
            serde_json::json!({
                "original_invoice_id": original.id,
                "credit_full_number": full_number,
                "credit_total_cents": totals.total_cents
            }).to_string()
        ],
    )?;

    tx.commit()?;

    get_invoice_detail(conn, &credit_id)
}
