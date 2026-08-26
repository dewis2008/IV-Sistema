use crate::domain::contracts::Invoice;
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
    if credit_amount_cents.abs() > max_creditable {
        return Err(AppError::Validation(format!(
            "Kredituojama suma ({}) viršija leistiną maksimalią sumą ({})",
            credit_amount_cents.abs(),
            max_creditable
        )));
    }

    Ok(())
}
