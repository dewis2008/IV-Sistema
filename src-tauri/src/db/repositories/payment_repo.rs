use crate::db::repositories::invoice_repo::get_invoice_by_id;
use crate::domain::contracts::{Payment, RecordPaymentRequest, ReversePaymentRequest};
use crate::domain::payment::validate_payment;
use crate::error::AppError;
use rusqlite::{params, Connection};
use uuid::Uuid;

pub fn list_payments_by_invoice(
    conn: &Connection,
    invoice_id: &str,
) -> Result<Vec<Payment>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, invoice_id, amount_cents, payment_date, payment_method,
                reference_number, notes, reversal_of_payment_id, created_at
         FROM payments
         WHERE invoice_id = ?1
         ORDER BY payment_date ASC, created_at ASC",
    )?;

    let payments = stmt
        .query_map(params![invoice_id], |row| {
            Ok(Payment {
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

    Ok(payments)
}

pub fn record_payment(
    conn: &mut Connection,
    req: &RecordPaymentRequest,
) -> Result<Payment, AppError> {
    crate::domain::validation::validate_iso_date(&req.payment_date, "Mokėjimo data")?;

    let invoice = get_invoice_by_id(conn, &req.invoice_id)?;
    if invoice.status != "issued" {
        return Err(AppError::Validation(
            "Mokėjimą galima registruoti tik išrašytai (issued) sąskaitai".into(),
        ));
    }
    if invoice.kind == "credit_note" {
        return Err(AppError::Validation(
            "Kreditinei sąskaitai tiesioginis mokėjimas neregistruojamas".into(),
        ));
    }

    let credited_cents: i64 = {
        let mut credit_stmt = conn.prepare(
            "SELECT COALESCE(SUM(total_cents), 0) FROM invoices WHERE original_invoice_id = ?1 AND status = 'issued'",
        )?;
        credit_stmt.query_row(params![req.invoice_id], |row| row.get(0))?
    };

    let effective_total = invoice.total_cents - credited_cents.abs();
    let remaining_cents = effective_total - invoice.paid_cents;
    let max_refundable = invoice.paid_cents;

    validate_payment(req.amount_cents, remaining_cents, max_refundable)?;

    let payment_id = Uuid::new_v4().to_string();

    {
        let tx = conn.transaction()?;

        tx.execute(
            "INSERT INTO payments (
                id, invoice_id, amount_cents, payment_date, payment_method, reference_number, notes
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                payment_id,
                req.invoice_id,
                req.amount_cents,
                req.payment_date,
                req.payment_method,
                req.reference_number,
                req.notes
            ],
        )?;

        let event_type = if req.amount_cents < 0 {
            "payment_refunded"
        } else {
            "payment_recorded"
        };

        let event_id = Uuid::new_v4().to_string();
        tx.execute(
            "INSERT INTO invoice_events (id, invoice_id, event_type, payload_json)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                event_id,
                req.invoice_id,
                event_type,
                serde_json::json!({
                    "payment_id": payment_id,
                    "amount_cents": req.amount_cents,
                    "method": req.payment_method
                }).to_string()
            ],
        )?;

        tx.commit()?;
    }

    let mut stmt = conn.prepare(
        "SELECT id, invoice_id, amount_cents, payment_date, payment_method,
                reference_number, notes, reversal_of_payment_id, created_at
         FROM payments WHERE id = ?1",
    )?;

    let payment = stmt.query_row(params![payment_id], |row| {
        Ok(Payment {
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
    })?;

    Ok(payment)
}

pub fn reverse_payment(
    conn: &mut Connection,
    req: &ReversePaymentRequest,
) -> Result<Payment, AppError> {
    let (invoice_id, orig_amount) = {
        let mut stmt = conn.prepare(
            "SELECT invoice_id, amount_cents FROM payments WHERE id = ?1",
        )?;
        stmt.query_row(params![req.payment_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
            ))
        })
        .map_err(|_| AppError::NotFound("Mokėjimas nerastas".into()))?
    };

    if orig_amount <= 0 {
        return Err(AppError::Validation(
            "Negalima atšaukti jau atšaukto arba neigiamo mokėjimo".into(),
        ));
    }

    let already_reversed: i64 = {
        let mut check_stmt = conn.prepare(
            "SELECT COUNT(*) FROM payments WHERE reversal_of_payment_id = ?1",
        )?;
        check_stmt.query_row(params![req.payment_id], |row| row.get(0))?
    };

    if already_reversed > 0 {
        return Err(AppError::Conflict("Šis mokėjimas jau yra atšauktas".into()));
    }

    let invoice = get_invoice_by_id(conn, &invoice_id)?;
    validate_payment(-orig_amount, 0, invoice.paid_cents)?;

    let reversal_id = Uuid::new_v4().to_string();
    let reversal_amount = -orig_amount;
    let today_str = chrono::Local::now().format("%Y-%m-%d").to_string();
    let notes = format!("Mokėjimo atšaukimas (reversas). Priežastis: {}", req.reason);

    {
        let tx = conn.transaction()?;

        tx.execute(
            "INSERT INTO payments (
                id, invoice_id, amount_cents, payment_date, payment_method, reference_number, notes, reversal_of_payment_id
             ) VALUES (?1, ?2, ?3, ?4, 'other', 'REVERSAL', ?5, ?6)",
            params![
                reversal_id,
                invoice_id,
                reversal_amount,
                today_str,
                notes,
                req.payment_id
            ],
        )?;

        let event_id = Uuid::new_v4().to_string();
        tx.execute(
            "INSERT INTO invoice_events (id, invoice_id, event_type, payload_json)
             VALUES (?1, ?2, 'payment_reversed', ?3)",
            params![
                event_id,
                invoice_id,
                serde_json::json!({
                    "original_payment_id": req.payment_id,
                    "reversal_payment_id": reversal_id,
                    "amount_cents": reversal_amount,
                    "reason": req.reason
                }).to_string()
            ],
        )?;

        tx.commit()?;
    }

    let mut stmt = conn.prepare(
        "SELECT id, invoice_id, amount_cents, payment_date, payment_method,
                reference_number, notes, reversal_of_payment_id, created_at
         FROM payments WHERE id = ?1",
    )?;

    let payment = stmt.query_row(params![reversal_id], |row| {
        Ok(Payment {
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
    })?;

    Ok(payment)
}
