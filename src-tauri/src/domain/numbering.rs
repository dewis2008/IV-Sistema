use crate::error::AppError;

pub fn format_invoice_number(series: &str, number: i64, digit_count: i64) -> String {
    let width = digit_count.clamp(1, 10) as usize;
    format!("{}-{:0width$}", series.trim(), number, width = width)
}

pub fn validate_series_code(series: &str) -> Result<(), AppError> {
    let trimmed = series.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation("Serija negali būti tuščia".into()));
    }
    if trimmed.len() > 10 {
        return Err(AppError::Validation(
            "Serijos kodas negali viršyti 10 simbolių".into(),
        ));
    }
    for c in trimmed.chars() {
        if !c.is_ascii_alphanumeric() && c != '-' && c != '_' {
            return Err(AppError::Validation(
                "Serija gali būti sudaryta tik iš raidžių, skaitmenų ir brūkšnelio".into(),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_invoice_number() {
        assert_eq!(format_invoice_number("IV", 1, 4), "IV-0001");
        assert_eq!(format_invoice_number("SF", 42, 6), "SF-000042");
        assert_eq!(format_invoice_number("KS", 12345, 4), "KS-12345");
    }

    #[test]
    fn test_validate_series_code() {
        assert!(validate_series_code("IV").is_ok());
        assert!(validate_series_code("SF-2026").is_ok());
        assert!(validate_series_code("").is_err());
        assert!(validate_series_code("SF 2026").is_err());
    }
}
