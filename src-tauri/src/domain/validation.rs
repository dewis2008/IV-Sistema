use crate::error::AppError;
use chrono::NaiveDate;

/// Patikrina, ar eilutė yra teisinga ISO 8601 data (YYYY-MM-DD)
pub fn validate_iso_date(date_str: &str, field_name: &str) -> Result<NaiveDate, AppError> {
    let trimmed = date_str.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation(format!("{field_name} yra privaloma")));
    }
    NaiveDate::parse_from_str(trimmed, "%Y-%m-%d").map_err(|_| {
        AppError::Validation(format!(
            "{field_name} turi būti teisingo datos formato (YYYY-MM-DD)"
        ))
    })
}

/// Patikrina datų intervalą: abi datos turi būti galiojančios ir date_from <= date_to
pub fn validate_date_range(from_str: &str, to_str: &str) -> Result<(NaiveDate, NaiveDate), AppError> {
    let from = validate_iso_date(from_str, "Pradžios data (date_from)")?;
    let to = validate_iso_date(to_str, "Pabaigos data (date_to)")?;
    if to < from {
        return Err(AppError::Validation(
            "Pabaigos data negali būti ankstesnė už pradžios datą".into(),
        ));
    }
    Ok((from, to))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_iso_date() {
        assert!(validate_iso_date("2026-08-27", "Data").is_ok());
        assert!(validate_iso_date("2025-01-01", "Data").is_ok());
        assert!(validate_iso_date("2026-02-29", "Data").is_err()); // 2026 not leap year
        assert!(validate_iso_date("invalid-date", "Data").is_err());
        assert!(validate_iso_date("", "Data").is_err());
    }

    #[test]
    fn test_validate_date_range() {
        assert!(validate_date_range("2026-01-01", "2026-12-31").is_ok());
        assert!(validate_date_range("2026-05-01", "2026-05-01").is_ok());
        assert!(validate_date_range("2026-12-31", "2026-01-01").is_err());
    }
}
