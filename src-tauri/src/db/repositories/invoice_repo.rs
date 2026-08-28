use crate::db::repositories::client_repo::get_client_by_id;
use crate::db::repositories::seller_repo::get_seller_by_id;
use crate::domain::contracts::{
    Client, CreateCreditNoteRequest, Invoice, InvoiceDetail, InvoiceFilterQuery, InvoiceItem,
    InvoiceItemInput, InvoiceListResponse, SaveDraftRequest, SellerProfile,
};
use crate::domain::credit_note::validate_credit_note_request;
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
    match (&query.date_from, &query.date_to) {
        (Some(date_from), Some(date_to)) if !date_from.is_empty() && !date_to.is_empty() => {
            crate::domain::validation::validate_date_range(date_from, date_to)?;
        }
        _ => {}
    }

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
            crate::domain::validation::validate_iso_date(d_from, "Filtro pradžios data")?;
            params_vec.push(Box::new(d_from.clone()));
            where_clauses.push(format!("issue_date >= ?{}", params_vec.len()));
        }
    }

    if let Some(ref d_to) = query.date_to {
        if !d_to.is_empty() {
            crate::domain::validation::validate_iso_date(d_to, "Filtro pabaigos data")?;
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
                   i.subtotal_cents, i.total_cents, i.notes, i.payment_terms,
                   i.currency, i.original_invoice_id, i.seller_snapshot_json, i.client_snapshot_json,
                   i.canonical_hash, i.generator_version, i.created_at,
                   i.updated_at, i.issued_at,
                   c.name AS client_name,
                   COALESCE((SELECT SUM(amount_cents) FROM payments WHERE invoice_id = i.id), 0) AS paid_cents,
                   COALESCE((
                       SELECT -SUM(credit.total_cents)
                       FROM invoices credit
                       WHERE credit.original_invoice_id = i.id
                         AND credit.kind = 'credit_note'
                         AND credit.status = 'issued'
                   ), 0) AS credited_cents
            FROM invoices i
            JOIN clients c ON i.client_id = c.id
        ), calculated_invoices AS (
            SELECT *,
                   CASE
                       WHEN kind = 'credit_note' THEN 'credited'
                       WHEN status = 'draft' THEN 'unpaid'
                       WHEN (paid_cents + credited_cents >= total_cents)
                           THEN CASE WHEN credited_cents > 0 AND paid_cents = 0 THEN 'credited' ELSE 'paid' END
                       WHEN due_date < ?{today_idx} THEN 'overdue'
                       WHEN (paid_cents + credited_cents > 0) THEN 'partial'
                       ELSE 'unpaid'
                   END AS payment_status
            FROM enriched_invoices
        )"
    );

    let count_sql = format!(
        "{}
         SELECT COUNT(*) FROM calculated_invoices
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
                subtotal_cents, total_cents, notes, payment_terms,
                currency, original_invoice_id, seller_snapshot_json, client_snapshot_json,
                canonical_hash, generator_version, created_at,
                updated_at, issued_at, paid_cents, credited_cents, payment_status
         FROM calculated_invoices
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
                total_cents: row.get(13)?,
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
                paid_cents: row.get(25)?,
                credited_cents: row.get(26)?,
                payment_status: row.get(27)?,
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
                subtotal_cents, total_cents, notes, payment_terms,
                currency, original_invoice_id, seller_snapshot_json, client_snapshot_json,
                canonical_hash, generator_version, created_at,
                updated_at, issued_at,
                COALESCE((SELECT SUM(amount_cents) FROM payments WHERE invoice_id = invoices.id), 0) AS paid_cents,
                COALESCE((
                    SELECT -SUM(credit.total_cents)
                    FROM invoices credit
                    WHERE credit.original_invoice_id = invoices.id
                      AND credit.kind = 'credit_note'
                      AND credit.status = 'issued'
                ), 0) AS credited_cents
         FROM invoices
         WHERE id = ?1",
    )?;

    let today = Local::now().date_naive();

    let invoice = stmt
        .query_row(params![id], |row| {
            let kind: String = row.get(4)?;
            let total_cents: i64 = row.get(13)?;
            let due_date: String = row.get(11)?;
            let paid_cents: i64 = row.get(25)?;
            let credited_cents: i64 = row.get(26)?;
            let status: String = row.get(5)?;

            let payment_status = if status == "draft" {
                "unpaid".to_string()
            } else {
                derive_payment_status(
                    &kind,
                    total_cents,
                    paid_cents,
                    credited_cents,
                    &due_date,
                    today,
                )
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
                unit_price_cents, subtotal_cents, total_cents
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
                subtotal_cents: row.get(7)?,
                total_cents: row.get(8)?,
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
    crate::domain::validation::validate_iso_date(&req.issue_date, "Išrašymo data")?;
    crate::domain::validation::validate_iso_date(&req.service_date, "Paslaugos data")?;
    crate::domain::validation::validate_iso_date(&req.due_date, "Apmokėjimo terminas")?;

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
        );
        calculated_lines.push(calc);
    }
    let totals = calculate_document_totals(&calculated_lines);

    let tx = conn.transaction()?;

    tx.execute(
        "INSERT INTO invoices (
            id, seller_profile_id, client_id, series_id, kind, status,
            issue_date, service_date, due_date, subtotal_cents, total_cents,
            notes, payment_terms, updated_at
         ) VALUES (?1, ?2, ?3, ?4, 'invoice', 'draft', ?5, ?6, ?7, ?8, ?9, ?10, ?11, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
         ON CONFLICT(id) DO UPDATE SET
            seller_profile_id = excluded.seller_profile_id,
            client_id = excluded.client_id,
            series_id = excluded.series_id,
            issue_date = excluded.issue_date,
            service_date = excluded.service_date,
            due_date = excluded.due_date,
            subtotal_cents = excluded.subtotal_cents,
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
                unit_price_cents, subtotal_cents, total_cents
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                item_id,
                id,
                (idx + 1) as i64,
                item.description,
                item.unit,
                calc.quantity_micros,
                calc.unit_price_cents,
                calc.subtotal_cents,
                calc.total_cents
            ],
        )?;
    }

    tx.commit()?;

    get_invoice_detail(conn, &id)
}

pub fn delete_invoice(conn: &mut Connection, id: &str) -> Result<(), AppError> {
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    
    let mut series_ids = Vec::new();
    {
        let mut stmt = tx.prepare(
            "WITH RECURSIVE descendants(id, series_id) AS (
                 SELECT id, series_id FROM invoices WHERE id = ?1
                 UNION ALL
                 SELECT i.id, i.series_id FROM invoices i JOIN descendants d ON i.original_invoice_id = d.id
             )
             SELECT DISTINCT series_id FROM descendants WHERE series_id IS NOT NULL",
        )?;
        let rows = stmt.query_map(params![id], |row| row.get::<_, String>(0))?;
        for row in rows {
            if let Ok(sid) = row {
                series_ids.push(sid);
            }
        }
    }

    tx.execute(
        "DELETE FROM payments
         WHERE invoice_id IN (
             WITH RECURSIVE descendants(id) AS (
                 SELECT id FROM invoices WHERE id = ?1
                 UNION ALL
                 SELECT i.id FROM invoices i JOIN descendants d ON i.original_invoice_id = d.id
             )
             SELECT id FROM descendants
         )",
        params![id],
    )?;
    let deleted = tx.execute(
        "DELETE FROM invoices
         WHERE id IN (
             WITH RECURSIVE descendants(id) AS (
                 SELECT id FROM invoices WHERE id = ?1
                 UNION ALL
                 SELECT i.id FROM invoices i JOIN descendants d ON i.original_invoice_id = d.id
             )
             SELECT id FROM descendants
         )",
        params![id],
    )?;
    if deleted == 0 {
        return Err(AppError::NotFound("Sąskaita nerasta".into()));
    }

    // Jeigu ištrynus sąskaitas, konkrečioje serijoje nebeliko nei vienos *išrašytos* sąskaitos,
    // automatiškai atstatome serijos kitą numerį į 1 (patogu testavimui).
    for sid in series_ids {
        let count: i64 = tx.query_row(
            "SELECT COUNT(*) FROM invoices WHERE series_id = ?1 AND status = 'issued'", 
            params![&sid], 
            |row| row.get(0)
        ).unwrap_or(0);
        
        if count == 0 {
            let _ = tx.execute(
                "UPDATE document_series SET next_number = 1 WHERE id = ?1",
                params![&sid],
            );
        }
    }

    tx.commit()?;
    Ok(())
}

pub fn issue_invoice(
    conn: &mut Connection,
    invoice_id: &str,
    series_id: &str,
) -> Result<InvoiceDetail, AppError> {
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;

    let (seller_id, client_id, status, issue_date, service_date, due_date, notes, payment_terms) = {
        let mut stmt = tx.prepare(
            "SELECT seller_profile_id, client_id, status, issue_date, service_date, due_date, notes, payment_terms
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
                row.get::<_, Option<String>>(6)?,
                row.get::<_, Option<String>>(7)?,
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
            "SELECT id, description, unit, quantity_micros, unit_price_cents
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

    let full_number = format_invoice_number(&series_code, next_number, digit_count)?;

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
            subtotal_cents: calc.subtotal_cents,
            total_cents: calc.total_cents,
        });
    }
    let totals = calculate_document_totals(&calculated_lines);

    let seller_snapshot_json = serde_json::to_string(&seller)?;
    let client_snapshot_json = serde_json::to_string(&client)?;

    let canonical_hash = compute_canonical_hash(
        &full_number,
        &issue_date,
        &service_date,
        &due_date,
        notes.as_deref(),
        payment_terms.as_deref(),
        &seller_snapshot_json,
        &client_snapshot_json,
        &items_for_hash,
        totals.subtotal_cents,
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
            total_cents = ?6,
            seller_snapshot_json = ?7,
            client_snapshot_json = ?8,
            canonical_hash = ?9,
            generator_version = ?10,
            issued_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?11",
        params![
            series_id,
            series_code,
            next_number,
            full_number,
            totals.subtotal_cents,
            totals.total_cents,
            seller_snapshot_json,
            client_snapshot_json,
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
        );
        calculated_lines.push(crate::domain::money::LineCalculation {
            quantity_micros: calc.quantity_micros,
            unit_price_cents: calc.unit_price_cents,
            subtotal_cents: -calc.subtotal_cents.abs(),
            total_cents: -calc.total_cents.abs(),
        });
    }
    let totals = calculate_document_totals(&calculated_lines);

    validate_credit_note_request(req, &original, totals.total_cents, existing_credit.abs())?;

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

    let full_number = format_invoice_number(&series_code, next_number, digit_count)?;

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
            subtotal_cents: calc.subtotal_cents,
            total_cents: calc.total_cents,
        };
        items_for_hash.push(inv_item);
        prepared_items.push((item_id, item, calc, (idx + 1) as i64));
    }

    let canonical_hash = compute_canonical_hash(
        &full_number,
        &req.issue_date,
        &req.issue_date,
        &req.issue_date,
        Some(&notes),
        None,
        &seller_json,
        &client_json,
        &items_for_hash,
        totals.subtotal_cents,
        totals.total_cents,
    );

    tx.execute(
        "INSERT INTO invoices (
            id, seller_profile_id, client_id, series_id, kind, status,
            series, number, full_number, issue_date, service_date, due_date,
            subtotal_cents, total_cents, notes, original_invoice_id,
            seller_snapshot_json, client_snapshot_json,
            canonical_hash, generator_version, issued_at
         ) VALUES (
            ?1, ?2, ?3, ?4, 'credit_note', 'draft',
            ?5, ?6, ?7, ?8, ?8, ?8,
            ?9, ?10, ?11, ?12,
            ?13, ?14,
            ?15, ?16, strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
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
            totals.total_cents,
            notes,
            original.id,
            seller_json,
            client_json,
            canonical_hash,
            GENERATOR_VERSION
        ],
    )?;

    for (item_id, item, calc, pos) in prepared_items {
        tx.execute(
            "INSERT INTO invoice_items (
                id, invoice_id, position, description, unit, quantity_micros,
                unit_price_cents, subtotal_cents, total_cents
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                item_id,
                credit_id,
                pos,
                item.description,
                item.unit,
                calc.quantity_micros,
                calc.unit_price_cents,
                calc.subtotal_cents,
                calc.total_cents
            ],
        )?;
    }

    tx.execute(
        "UPDATE invoices SET status = 'issued', issued_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE id = ?1",
        params![credit_id],
    )?;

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
