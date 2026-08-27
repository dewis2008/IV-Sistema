use crate::error::AppError;

pub fn format_invoice_number(
    series: &str,
    number: i64,
    digit_count: i64,
) -> Result<String, AppError> {
    validate_next_number(number)?;
    validate_digit_count(digit_count)?;
    let width = digit_count as usize;
    Ok(format!(
        "{}-{:0width$}",
        series.trim(),
        number,
        width = width
    ))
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

pub fn validate_next_number(next_number: i64) -> Result<(), AppError> {
    if !(1..i64::MAX).contains(&next_number) {
        return Err(AppError::Validation(
            "Kitas dokumento numeris turi būti nuo 1 iki 9223372036854775806".into(),
        ));
    }
    Ok(())
}

pub fn validate_digit_count(digit_count: i64) -> Result<(), AppError> {
    if !(1..=10).contains(&digit_count) {
        return Err(AppError::Validation(
            "Skaitmenų kiekis turi būti nuo 1 iki 10".into(),
        ));
    }
    Ok(())
}

pub fn validate_doc_type(doc_type: &str) -> Result<(), AppError> {
    if !matches!(doc_type, "invoice" | "credit_note") {
        return Err(AppError::Validation(
            "Dokumento tipas turi būti invoice arba credit_note".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_invoice_number() {
        assert_eq!(format_invoice_number("IV", 1, 4).unwrap(), "IV-0001");
        assert_eq!(format_invoice_number("SF", 42, 6).unwrap(), "SF-000042");
        assert_eq!(format_invoice_number("KS", 12345, 4).unwrap(), "KS-12345");
        assert!(format_invoice_number("IV", -1, 4).is_err());
        assert!(format_invoice_number("IV", 1, 11).is_err());
    }

    #[test]
    fn test_validate_series_code() {
        assert!(validate_series_code("IV").is_ok());
        assert!(validate_series_code("SF-2026").is_ok());
        assert!(validate_series_code("").is_err());
        assert!(validate_series_code("SF 2026").is_err());
    }

    #[test]
    fn test_validate_series_fields() {
        assert!(validate_next_number(1).is_ok());
        assert!(validate_next_number(0).is_err());
        assert!(validate_next_number(-10).is_err());
        assert!(validate_next_number(i64::MAX).is_err());

        assert!(validate_digit_count(1).is_ok());
        assert!(validate_digit_count(10).is_ok());
        assert!(validate_digit_count(0).is_err());
        assert!(validate_digit_count(11).is_err());

        assert!(validate_doc_type("invoice").is_ok());
        assert!(validate_doc_type("credit_note").is_ok());
        assert!(validate_doc_type("quote").is_err());
    }
}
