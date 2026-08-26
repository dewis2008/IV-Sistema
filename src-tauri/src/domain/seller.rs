use crate::error::AppError;

pub fn validate_iban_lt(iban: &str) -> Result<(), AppError> {
    let clean: String = iban.chars().filter(|c| !c.is_whitespace()).collect();
    if clean.len() != 20 {
        return Err(AppError::Validation(
            "Lietuviškas IBAN numeris privalo turėti 20 simbolių (pvz., LT001234567890123456)".into(),
        ));
    }
    if !clean.starts_with("LT") {
        return Err(AppError::Validation(
            "Lietuviškas IBAN privalo prasidėti 'LT' prefiksu".into(),
        ));
    }
    for c in clean[2..].chars() {
        if !c.is_ascii_digit() {
            return Err(AppError::Validation(
                "IBAN simboliai po LT privalo būti skaitmenys".into(),
            ));
        }
    }
    Ok(())
}

pub fn validate_vat_code_lt(vat_code: &str) -> Result<(), AppError> {
    let clean: String = vat_code.chars().filter(|c| !c.is_whitespace()).collect();
    if !clean.starts_with("LT") {
        return Err(AppError::Validation(
            "Lietuviškas PVM mokėtojo kodas privalo prasidėti 'LT'".into(),
        ));
    }
    let digits = &clean[2..];
    if digits.len() != 9 && digits.len() != 12 {
        return Err(AppError::Validation(
            "Lietuviškas PVM kodas privalo turėti 9 (įmonėms) arba 12 (kitiems) skaitmenų".into(),
        ));
    }
    for c in digits.chars() {
        if !c.is_ascii_digit() {
            return Err(AppError::Validation(
                "PVM kodo reikšmė po 'LT' gali būti tik skaitmenys".into(),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_iban_validation() {
        assert!(validate_iban_lt("LT123456789012345678").is_ok());
        assert!(validate_iban_lt("LT 12 3456 7890 1234 5678").is_ok());
        assert!(validate_iban_lt("LV123456789012345678").is_err());
        assert!(validate_iban_lt("LT1234").is_err());
    }

    #[test]
    fn test_vat_validation() {
        assert!(validate_vat_code_lt("LT123456789").is_ok());
        assert!(validate_vat_code_lt("LT123456789012").is_ok());
        assert!(validate_vat_code_lt("123456789").is_err());
        assert!(validate_vat_code_lt("LT12345").is_err());
    }
}
