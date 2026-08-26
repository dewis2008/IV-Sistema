use crate::error::AppError;

pub fn validate_tax_profile(name: &str, rate_basis_points: i64) -> Result<(), AppError> {
    if name.trim().is_empty() {
        return Err(AppError::Validation(
            "Mokesčių profilio pavadinimas negali būti tuščias".into(),
        ));
    }
    if rate_basis_points < 0 || rate_basis_points > 10_000 {
        return Err(AppError::Validation(
            "PVM tarifas privalo būti tarp 0% ir 100% (0-10000 bazinių punktų)".into(),
        ));
    }
    Ok(())
}
