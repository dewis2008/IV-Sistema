use crate::error::AppError;
use chrono::NaiveDate;

pub fn validate_payment(amount_cents: i64, remaining_cents: i64) -> Result<(), AppError> {
    if amount_cents <= 0 {
        return Err(AppError::Validation(
            "Mokėjimo suma privalo būti didesnė už 0".into(),
        ));
    }
    if amount_cents > remaining_cents {
        return Err(AppError::Validation(format!(
            "Mokėjimo suma ({}) viršija neapmokėtą sąskaitos likutį ({})",
            amount_cents, remaining_cents
        )));
    }
    Ok(())
}

pub fn derive_payment_status(
    kind: &str,
    total_cents: i64,
    paid_cents: i64,
    credited_cents: i64,
    due_date_str: &str,
    current_date: NaiveDate,
) -> String {
    if kind == "credit_note" {
        return "credited".to_string();
    }

    let settled_cents = paid_cents + credited_cents;

    if settled_cents >= total_cents {
        return if credited_cents > 0 && paid_cents == 0 {
            "credited".to_string()
        } else {
            "paid".to_string()
        };
    }

    let is_past_due = if let Ok(due_date) = NaiveDate::parse_from_str(due_date_str, "%Y-%m-%d") {
        due_date < current_date
    } else {
        false
    };

    if settled_cents > 0 {
        if is_past_due {
            "overdue".to_string()
        } else {
            "partial".to_string()
        }
    } else if is_past_due {
        "overdue".to_string()
    } else {
        "unpaid".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_derive_payment_status() {
        let today = NaiveDate::from_ymd_opt(2026, 8, 26).unwrap();

        // Pilnai apmokėta
        assert_eq!(derive_payment_status("invoice", 1000, 1000, 0, "2026-08-20", today), "paid");

        // Neapmokėta ir nepradelsta
        assert_eq!(derive_payment_status("invoice", 1000, 0, 0, "2026-09-01", today), "unpaid");

        // Neapmokėta ir pradelsta
        assert_eq!(derive_payment_status("invoice", 1000, 0, 0, "2026-08-20", today), "overdue");

        // Dalinai apmokėta ir nepradelsta
        assert_eq!(derive_payment_status("invoice", 1000, 500, 0, "2026-09-01", today), "partial");

        // Pilnai padengta kreditine neturi likti nei neapmokėta, nei pradelsta.
        assert_eq!(derive_payment_status("invoice", 1000, 0, 1000, "2026-08-20", today), "credited");

        // Nulinės vertės sąskaita neturi būti nei neapmokėta, nei pradelsta.
        assert_eq!(derive_payment_status("invoice", 0, 0, 0, "2026-08-20", today), "paid");

        // Kreditinė sąskaita
        assert_eq!(derive_payment_status("credit_note", -500, 0, 0, "2026-08-20", today), "credited");
    }
}
