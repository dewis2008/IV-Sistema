use crate::domain::contracts::SaveClientRequest;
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

pub fn validate_client(req: &SaveClientRequest) -> Result<(), AppError> {
    validate_client_name(&req.name)?;
    validate_client_address(&req.address)?;

    match req.client_type.as_str() {
        "company" => {
            let code_empty = req.code.as_deref().unwrap_or("").trim().is_empty();
            if code_empty {
                return Err(AppError::Validation(
                    "Juridiniam asmeniui (įmonei) įmonės kodas yra privalomas pagal VMI reikalavimus".into(),
                ));
            }
        }
        "individual" => {}
        _ => {
            return Err(AppError::Validation(
                "Kliento tipas privalo būti 'company' arba 'individual'".into(),
            ));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_client_company_requires_code() {
        let req_valid_company = SaveClientRequest {
            id: None,
            client_type: "company".into(),
            name: "UAB Verslas".into(),
            code: Some("300123456".into()),
            address: "Gedimino pr. 1, Vilnius".into(),
            email: None,
            phone: None,
            notes: None,
            is_archived: false,
        };
        assert!(validate_client(&req_valid_company).is_ok());

        let req_missing_code = SaveClientRequest {
            id: None,
            client_type: "company".into(),
            name: "UAB Verslas".into(),
            code: None,
            address: "Gedimino pr. 1, Vilnius".into(),
            email: None,
            phone: None,
            notes: None,
            is_archived: false,
        };
        assert!(validate_client(&req_missing_code).is_err());

        let req_empty_code = SaveClientRequest {
            id: None,
            client_type: "company".into(),
            name: "UAB Verslas".into(),
            code: Some("   ".into()),
            address: "Gedimino pr. 1, Vilnius".into(),
            email: None,
            phone: None,
            notes: None,
            is_archived: false,
        };
        assert!(validate_client(&req_empty_code).is_err());
    }

    #[test]
    fn test_validate_client_individual_optional_code() {
        let req_individual_no_code = SaveClientRequest {
            id: None,
            client_type: "individual".into(),
            name: "Jonas Jonaitis".into(),
            code: None,
            address: "Vilniaus g. 2, Kaunas".into(),
            email: None,
            phone: None,
            notes: None,
            is_archived: false,
        };
        assert!(validate_client(&req_individual_no_code).is_ok());
    }
}
