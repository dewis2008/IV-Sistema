use crate::domain::contracts::{CreateCreditNoteRequest, Invoice};
use crate::domain::validation::validate_iso_date;
use crate::error::AppError;

pub fn validate_credit_note_creation(
    original: &Invoice,
    credit_amount_cents: i64,
    existing_credit_cents: i64,
) -> Result<(), AppError> {
    if original.status != "issued" {
        return Err(AppError::Validation(
            "Kreditinė sąskaita gali būti išrašoma tik galutinai išleistai (issued) sąskaitai".into(),
        ));
    }
    if original.kind != "invoice" {
        return Err(AppError::Validation(
            "Negalima kurti kreditinės sąskaitos kitai kreditinei sąskaitai".into(),
        ));
    }

    let max_creditable = original.total_cents - existing_credit_cents;
    if max_creditable <= 0 {
        return Err(AppError::Validation(
            "Originali sąskaita jau yra pilnai kredituota".into(),
        ));
    }

    if credit_amount_cents.abs() == 0 {
        return Err(AppError::Validation(
            "Bendra kredituojama suma privalo būti didesnė už 0".into(),
        ));
    }

    if credit_amount_cents.abs() > max_creditable {
        return Err(AppError::Validation(format!(
            "Kredituojama suma ({}) viršija leistiną maksimalią sumą ({})",
            credit_amount_cents.abs(),
            max_creditable
        )));
    }

    Ok(())
}

pub fn validate_credit_note_request(
    req: &CreateCreditNoteRequest,
    original: &Invoice,
    credit_amount_cents: i64,
    existing_credit_cents: i64,
) -> Result<(), AppError> {
    let issue_date = validate_iso_date(&req.issue_date, "Išrašymo data")?;
    let original_issue_date =
        validate_iso_date(&original.issue_date, "Originalios sąskaitos išrašymo data")?;
    if issue_date < original_issue_date {
        return Err(AppError::Validation(
            "Kreditinės sąskaitos išrašymo data negali būti ankstesnė už originalios sąskaitos išrašymo datą".into(),
        ));
    }

    if req.reason.trim().is_empty() {
        return Err(AppError::Validation(
            "Kreditavimo priežastis yra privaloma".into(),
        ));
    }

    if req.items.is_empty() {
        return Err(AppError::Validation(
            "Kreditinėje sąskaitoje privalo būti bent viena pozicija".into(),
        ));
    }

    for (idx, item) in req.items.iter().enumerate() {
        if item.description.trim().is_empty() {
            return Err(AppError::Validation(format!(
                "Eilutės #{} aprašymas negali būti tuščias",
                idx + 1
            )));
        }
        if item.unit.trim().is_empty() {
            return Err(AppError::Validation(format!(
                "Eilutės #{} matavimo vienetas negali būti tuščias",
                idx + 1
            )));
        }
        if item.quantity_micros <= 0 {
            return Err(AppError::Validation(format!(
                "Eilutės #{} kiekis privalo būti teigiamas",
                idx + 1
            )));
        }
        if item.unit_price_cents < 0 {
            return Err(AppError::Validation(format!(
                "Eilutės #{} kaina negali būti neigiama",
                idx + 1
            )));
        }
    }

    validate_credit_note_creation(original, credit_amount_cents, existing_credit_cents)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::contracts::InvoiceItemInput;

    fn sample_issued_invoice() -> Invoice {
        Invoice {
            id: "inv-1".into(),
            seller_profile_id: "seller-1".into(),
            client_id: "client-1".into(),
            series_id: Some("ser-1".into()),
            kind: "invoice".into(),
            status: "issued".into(),
            series: Some("IV".into()),
            number: Some(1),
            full_number: Some("IV-0001".into()),
            issue_date: "2026-08-20".into(),
            service_date: "2026-08-20".into(),
            due_date: "2026-09-03".into(),
            subtotal_cents: 10_000,
            total_cents: 10_000,
            paid_cents: 0,
            credited_cents: 0,
            payment_status: "unpaid".into(),
            notes: None,
            payment_terms: None,
            currency: "EUR".into(),
            original_invoice_id: None,
            seller_snapshot_json: None,
            client_snapshot_json: None,
            canonical_hash: None,
            generator_version: None,
            created_at: "2026-08-20T00:00:00Z".into(),
            updated_at: "2026-08-20T00:00:00Z".into(),
            issued_at: Some("2026-08-20T00:00:00Z".into()),
        }
    }

    #[test]
    fn test_credit_note_validation_success() {
        let inv = sample_issued_invoice();
        let req = CreateCreditNoteRequest {
            original_invoice_id: inv.id.clone(),
            series_id: "cred-ser-1".into(),
            issue_date: "2026-08-21".into(),
            reason: "Prekių grąžinimas".into(),
            items: vec![InvoiceItemInput {
                id: None,
                description: "Gražinama prekė".into(),
                unit: "vnt.".into(),
                quantity_micros: 1_000_000,
                unit_price_cents: 5000,
            }],
        };

        assert!(validate_credit_note_request(&req, &inv, -5000, 0).is_ok());
    }

    #[test]
    fn test_credit_note_validation_rejects_date_before_original_invoice() {
        let inv = sample_issued_invoice();
        let req = CreateCreditNoteRequest {
            original_invoice_id: inv.id.clone(),
            series_id: "cred-ser-1".into(),
            issue_date: "2026-01-01".into(),
            reason: "Prekių grąžinimas".into(),
            items: vec![InvoiceItemInput {
                id: None,
                description: "Gražinama prekė".into(),
                unit: "vnt.".into(),
                quantity_micros: 1_000_000,
                unit_price_cents: 5000,
            }],
        };

        let err = validate_credit_note_request(&req, &inv, -5000, 0).unwrap_err();
        assert!(err.to_string().contains("negali būti ankstesnė"));
    }

    #[test]
    fn test_credit_note_validation_empty_items_or_reason() {
        let inv = sample_issued_invoice();
        let req_empty_items = CreateCreditNoteRequest {
            original_invoice_id: inv.id.clone(),
            series_id: "cred-ser-1".into(),
            issue_date: "2026-08-21".into(),
            reason: "Prekių grąžinimas".into(),
            items: vec![],
        };
        assert!(validate_credit_note_request(&req_empty_items, &inv, 0, 0).is_err());

        let req_empty_reason = CreateCreditNoteRequest {
            original_invoice_id: inv.id.clone(),
            series_id: "cred-ser-1".into(),
            issue_date: "2026-08-21".into(),
            reason: "   ".into(),
            items: vec![InvoiceItemInput {
                id: None,
                description: "Gražinama prekė".into(),
                unit: "vnt.".into(),
                quantity_micros: 1_000_000,
                unit_price_cents: 5000,
            }],
        };
        assert!(validate_credit_note_request(&req_empty_reason, &inv, -5000, 0).is_err());
    }

    #[test]
    fn test_credit_note_validation_exceeding_total() {
        let inv = sample_issued_invoice();
        let req = CreateCreditNoteRequest {
            original_invoice_id: inv.id.clone(),
            series_id: "cred-ser-1".into(),
            issue_date: "2026-08-21".into(),
            reason: "Prekių grąžinimas".into(),
            items: vec![InvoiceItemInput {
                id: None,
                description: "Gražinama prekė".into(),
                unit: "vnt.".into(),
                quantity_micros: 1_000_000,
                unit_price_cents: 15000,
            }],
        };
        // Total is 10 000, trying to credit 15 000
        assert!(validate_credit_note_request(&req, &inv, -15000, 0).is_err());
    }

    #[test]
    fn test_credit_note_validation_zero_credit() {
        let inv = sample_issued_invoice();
        let req = CreateCreditNoteRequest {
            original_invoice_id: inv.id.clone(),
            series_id: "cred-ser-1".into(),
            issue_date: "2026-08-21".into(),
            reason: "Prekių grąžinimas".into(),
            items: vec![InvoiceItemInput {
                id: None,
                description: "Gražinama prekė".into(),
                unit: "vnt.".into(),
                quantity_micros: 1_000_000,
                unit_price_cents: 0,
            }],
        };
        assert!(validate_credit_note_request(&req, &inv, 0, 0).is_err());
    }
}
