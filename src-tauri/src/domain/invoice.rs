use crate::domain::contracts::{Client, InvoiceItem, InvoiceItemInput, SellerProfile};
use crate::error::AppError;
use sha2::{Digest, Sha256};

pub const GENERATOR_VERSION: &str = "iv-pdf-1.0.0";

/// Patikrina, ar sąskaita atitinka visus privalomus VMI išrašymo rekvizitus
pub fn validate_for_issue(
    seller: &SellerProfile,
    client: &Client,
    items: &[InvoiceItemInput],
    issue_date: &str,
    service_date: &str,
    due_date: &str,
) -> Result<(), AppError> {
    if seller.name.trim().is_empty() {
        return Err(AppError::Validation("Pardavėjo pavadinimas yra privalomas".into()));
    }
    if seller.code.trim().is_empty() {
        return Err(AppError::Validation("Pardavėjo asmens/įmonės kodas yra privalomas".into()));
    }
    if seller.address.trim().is_empty() {
        return Err(AppError::Validation("Pardavėjo adresas yra privalomas".into()));
    }
    if seller.iban.trim().is_empty() {
        return Err(AppError::Validation("Pardavėjo banko sąskaitos (IBAN) numeris yra privalomas".into()));
    }

    if client.name.trim().is_empty() {
        return Err(AppError::Validation("Pirkėjo pavadinimas / vardas yra privalomas".into()));
    }
    if client.address.trim().is_empty() {
        return Err(AppError::Validation("Pirkėjo adresas yra privalomas".into()));
    }

    if items.is_empty() {
        return Err(AppError::Validation("Sąskaitoje privalo būti bent viena prekė ar paslauga".into()));
    }

    for (idx, item) in items.iter().enumerate() {
        if item.description.trim().is_empty() {
            return Err(AppError::Validation(format!(
                "Eilutės #{} aprašymas negali būti tuščias",
                idx + 1
            )));
        }
        if item.unit.trim().is_empty() {
            return Err(AppError::Validation(format!(
                "Eilutės #{} matavimo vienetas negali būti tuščias",
                idx + 1
            )));
        }
        if item.quantity_micros == 0 {
            return Err(AppError::Validation(format!(
                "Eilutės #{} kiekis negali būti nulinis",
                idx + 1
            )));
        }
        if item.unit_price_cents < 0 {
            return Err(AppError::Validation(format!(
                "Eilutės #{} kaina negali būti neigiama",
                idx + 1
            )));
        }
    }

    if issue_date.trim().is_empty() {
        return Err(AppError::Validation("Išrašymo data yra privaloma".into()));
    }
    if service_date.trim().is_empty() {
        return Err(AppError::Validation("Paslaugos suteikimo data yra privaloma".into()));
    }
    if due_date.trim().is_empty() {
        return Err(AppError::Validation("Apmokėjimo terminas yra privalomas".into()));
    }

    Ok(())
}

/// Apskaičiuoja kanoninį SHA-256 maišos kodą išrašytos sąskaitos nekintamumui fiksuoti
pub fn compute_canonical_hash(
    full_number: &str,
    issue_date: &str,
    seller_json: &str,
    client_json: &str,
    items: &[InvoiceItem],
    subtotal_cents: i64,
    tax_cents: i64,
    total_cents: i64,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(full_number.as_bytes());
    hasher.update(b"|");
    hasher.update(issue_date.as_bytes());
    hasher.update(b"|");
    hasher.update(seller_json.as_bytes());
    hasher.update(b"|");
    hasher.update(client_json.as_bytes());
    hasher.update(b"|");
    for item in items {
        hasher.update(format!(
            "{}:{}:{}:{}:{}:{}|",
            item.position,
            item.description,
            item.quantity_micros,
            item.unit_price_cents,
            item.tax_rate_basis_points,
            item.total_cents
        ).as_bytes());
    }
    hasher.update(format!("{}:{}:{}", subtotal_cents, tax_cents, total_cents).as_bytes());

    hex::encode(hasher.finalize())
}
