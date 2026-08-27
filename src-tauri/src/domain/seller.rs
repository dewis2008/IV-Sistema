use crate::error::AppError;
use crate::domain::contracts::TaxProfile;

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

pub fn validate_income_recognition(income_recognition: &str) -> Result<(), AppError> {
    if matches!(income_recognition, "cash" | "accrual") {
        Ok(())
    } else {
        Err(AppError::Validation(
            "Pajamų pripažinimo principas turi būti 'cash' arba 'accrual'".into(),
        ))
    }
}

pub fn validate_income_recognition_transition(
    existing: &str,
    new_val: &str,
) -> Result<(), AppError> {
    if existing == "accrual" && new_val == "cash" {
        return Err(AppError::Validation(
            "Pagal VMI taisykles, pradėjus taikyti kaupimo apskaitos principą, grįžti prie pinigų apskaitos principo negalima (GPMĮ 8 str.).".into(),
        ));
    }
    Ok(())
}

pub fn validate_tax_profile(tax_profile: &TaxProfile) -> Result<(), AppError> {
    if !(0..=12).contains(&tax_profile.minimum_psd_months) {
        return Err(AppError::Validation(
            "Nedraustų mėnesių skaičius turi būti nuo 0 iki 12".into(),
        ));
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
    fn test_income_recognition_validation() {
        assert!(validate_income_recognition("cash").is_ok());
        assert!(validate_income_recognition("accrual").is_ok());
        assert!(validate_income_recognition("issued").is_err());
    }

    #[test]
    fn test_income_recognition_transition_validation() {
        assert!(validate_income_recognition_transition("cash", "cash").is_ok());
        assert!(validate_income_recognition_transition("cash", "accrual").is_ok());
        assert!(validate_income_recognition_transition("accrual", "accrual").is_ok());
        assert!(validate_income_recognition_transition("accrual", "cash").is_err());
    }

    #[test]
    fn test_tax_profile_validation() {
        assert!(validate_tax_profile(&TaxProfile::default()).is_ok());
        assert!(validate_tax_profile(&TaxProfile { minimum_psd_months: 13, ..TaxProfile::default() }).is_err());
    }
}

