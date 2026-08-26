use crate::error::AppError;

pub fn validate_client_name(name: &str) -> Result<(), AppError> {
    if name.trim().is_empty() {
        return Err(AppError::Validation(
            "Kliento pavadinimas / vardas negali būti tuščias".into(),
        ));
    }
    Ok(())
}

pub fn validate_client_address(address: &str) -> Result<(), AppError> {
    if address.trim().is_empty() {
        return Err(AppError::Validation(
            "Kliento adresas negali būti tuščias".into(),
        ));
    }
    Ok(())
}
