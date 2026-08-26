use crate::domain::contracts::{Client, InvoiceItem, InvoiceItemInput, SellerProfile};
use crate::error::AppError;
use chrono::NaiveDate;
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
        if item.quantity_micros <= 0 {
            return Err(AppError::Validation(format!(
                "Eilutės #{} kiekis privalo būti teigiamas",
                idx + 1
            )));
        }
        if item.unit_price_cents < 0 {
            return Err(AppError::Validation(format!(
                "Eilutės #{} kaina negali būti neigiama",
                idx + 1
            )));
        }
        if item.tax_rate_basis_points < 0 {
            return Err(AppError::Validation(format!(
                "Eilutės #{} PVM tarifas negali būti neigiamas",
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

    for date_str in [issue_date, service_date, due_date] {
        if NaiveDate::parse_from_str(date_str.trim(), "%Y-%m-%d").is_err() {
            return Err(AppError::Validation(
                "Neteisingas datos formatas (privaloma YYYY-MM-DD)".into(),
            ));
        }
    }

    Ok(())
}

/// Apskaičiuoja kanoninį SHA-256 maišos kodą išrašytos sąskaitos nekintamumui fiksuoti
#[allow(clippy::too_many_arguments)]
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

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_seller() -> SellerProfile {
        SellerProfile {
            id: "seller-1".into(),
            name: "Vardenis Pavardenis".into(),
            code: "123456789".into(),
            is_vat_payer: true,
            vat_code: Some("LT123456789".into()),
            address: "Vilniaus g. 1, Vilnius".into(),
            iban: "LT123456789012345678".into(),
            bank_name: "Swedbank".into(),
            email: "vardenis@example.lt".into(),
            phone: "+37060000000".into(),
            logo_data_url: None,
            is_active: true,
            created_at: "2026-08-26T00:00:00Z".into(),
            updated_at: "2026-08-26T00:00:00Z".into(),
        }
    }

    fn sample_client() -> Client {
        Client {
            id: "client-1".into(),
            client_type: "company".into(),
            name: "UAB Klientas".into(),
            code: Some("987654321".into()),
            vat_code: Some("LT987654321".into()),
            address: "Kauno g. 2, Kaunas".into(),
            email: Some("klientas@example.lt".into()),
            phone: None,
            notes: None,
            is_archived: false,
            created_at: "2026-08-26T00:00:00Z".into(),
            updated_at: "2026-08-26T00:00:00Z".into(),
        }
    }

    fn sample_items() -> Vec<InvoiceItemInput> {
        vec![InvoiceItemInput {
            id: None,
            description: "Programavimo paslaugos".into(),
            unit: "val.".into(),
            quantity_micros: 5_000_000,
            unit_price_cents: 5000,
            tax_rate_basis_points: 2100,
            tax_profile_id: None,
        }]
    }

    #[test]
    fn test_validate_for_issue_success() {
        let seller = sample_seller();
        let client = sample_client();
        let items = sample_items();
        let res = validate_for_issue(
            &seller,
            &client,
            &items,
            "2026-08-26",
            "2026-08-26",
            "2026-09-09",
        );
        assert!(res.is_ok());
    }

    #[test]
    fn test_validate_for_issue_invalid_dates() {
        let seller = sample_seller();
        let client = sample_client();
        let items = sample_items();

        let res_bad_format = validate_for_issue(
            &seller,
            &client,
            &items,
            "26-08-2026",
            "2026-08-26",
            "2026-09-09",
        );
        assert!(matches!(res_bad_format, Err(AppError::Validation(msg)) if msg.contains("Neteisingas datos formatas")));

        let res_invalid_date = validate_for_issue(
            &seller,
            &client,
            &items,
            "2026-02-31",
            "2026-08-26",
            "2026-09-09",
        );
        assert!(matches!(res_invalid_date, Err(AppError::Validation(msg)) if msg.contains("Neteisingas datos formatas")));
    }

    #[test]
    fn test_validate_for_issue_invalid_items() {
        let seller = sample_seller();
        let client = sample_client();

        // Nulinis kiekis
        let items_zero_qty = vec![InvoiceItemInput {
            id: None,
            description: "Test".into(),
            unit: "vnt.".into(),
            quantity_micros: 0,
            unit_price_cents: 100,
            tax_rate_basis_points: 2100,
            tax_profile_id: None,
        }];
        assert!(validate_for_issue(&seller, &client, &items_zero_qty, "2026-08-26", "2026-08-26", "2026-09-09").is_err());

        // Neigiamas kiekis
        let items_neg_qty = vec![InvoiceItemInput {
            id: None,
            description: "Test".into(),
            unit: "vnt.".into(),
            quantity_micros: -1_000_000,
            unit_price_cents: 100,
            tax_rate_basis_points: 2100,
            tax_profile_id: None,
        }];
        assert!(validate_for_issue(&seller, &client, &items_neg_qty, "2026-08-26", "2026-08-26", "2026-09-09").is_err());

        // Neigiama kaina
        let items_neg_price = vec![InvoiceItemInput {
            id: None,
            description: "Test".into(),
            unit: "vnt.".into(),
            quantity_micros: 1_000_000,
            unit_price_cents: -50,
            tax_rate_basis_points: 2100,
            tax_profile_id: None,
        }];
        assert!(validate_for_issue(&seller, &client, &items_neg_price, "2026-08-26", "2026-08-26", "2026-09-09").is_err());

        // Neigiamas PVM tarifas
        let items_neg_tax = vec![InvoiceItemInput {
            id: None,
            description: "Test".into(),
            unit: "vnt.".into(),
            quantity_micros: 1_000_000,
            unit_price_cents: 100,
            tax_rate_basis_points: -2100,
            tax_profile_id: None,
        }];
        assert!(validate_for_issue(&seller, &client, &items_neg_tax, "2026-08-26", "2026-08-26", "2026-09-09").is_err());
    }

    #[test]
    fn test_compute_canonical_hash() {
        let items = vec![InvoiceItem {
            id: "item-1".into(),
            invoice_id: "inv-1".into(),
            position: 1,
            description: "Konsultacija".into(),
            unit: "val.".into(),
            quantity_micros: 1_000_000,
            unit_price_cents: 5000,
            tax_rate_basis_points: 2100,
            subtotal_cents: 5000,
            tax_cents: 1050,
            total_cents: 6050,
            tax_profile_id: None,
        }];
        let hash1 = compute_canonical_hash("SF-0001", "2026-08-26", "{}", "{}", &items, 5000, 1050, 6050);
        let hash2 = compute_canonical_hash("SF-0001", "2026-08-26", "{}", "{}", &items, 5000, 1050, 6050);
        let hash3 = compute_canonical_hash("SF-0002", "2026-08-26", "{}", "{}", &items, 5000, 1050, 6050);
        assert_eq!(hash1, hash2);
        assert_ne!(hash1, hash3);
    }
}
