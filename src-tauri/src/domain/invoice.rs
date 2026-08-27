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
    if client.client_type == "company" {
        let code_empty = client.code.as_deref().unwrap_or("").trim().is_empty();
        if code_empty {
            return Err(AppError::Validation(
                "Pirkėjo (įmonės) kodas yra privalomas juridiniams asmenims pagal VMI reikalavimus".into(),
            ));
        }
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

    let parse_date = |date_str: &str| {
        NaiveDate::parse_from_str(date_str.trim(), "%Y-%m-%d").map_err(|_| {
            AppError::Validation("Neteisingas datos formatas (privaloma YYYY-MM-DD)".into())
        })
    };
    let issue_date = parse_date(issue_date)?;
    let _service_date = parse_date(service_date)?;
    let due_date = parse_date(due_date)?;

    if due_date < issue_date {
        return Err(AppError::Validation(
            "Apmokėjimo terminas negali būti ankstesnis už išrašymo datą".into(),
        ));
    }

    Ok(())
}

/// Apskaičiuoja kanoninį SHA-256 maišos kodą išrašytos sąskaitos nekintamumui fiksuoti
pub fn compute_canonical_hash(
    full_number: &str,
    issue_date: &str,
    service_date: &str,
    due_date: &str,
    notes: Option<&str>,
    payment_terms: Option<&str>,
    seller_json: &str,
    client_json: &str,
    items: &[InvoiceItem],
    subtotal_cents: i64,
    total_cents: i64,
) -> String {
    let mut hasher = Sha256::new();
    hash_field(&mut hasher, full_number);
    hash_field(&mut hasher, issue_date);
    hash_field(&mut hasher, service_date);
    hash_field(&mut hasher, due_date);
    hash_optional_field(&mut hasher, notes);
    hash_optional_field(&mut hasher, payment_terms);
    hash_field(&mut hasher, seller_json);
    hash_field(&mut hasher, client_json);
    hasher.update((items.len() as u64).to_be_bytes());
    for item in items {
        hasher.update(item.position.to_be_bytes());
        hash_field(&mut hasher, &item.description);
        hash_field(&mut hasher, &item.unit);
        hasher.update(item.quantity_micros.to_be_bytes());
        hasher.update(item.unit_price_cents.to_be_bytes());
        hasher.update(item.total_cents.to_be_bytes());
    }
    hasher.update(subtotal_cents.to_be_bytes());
    hasher.update(total_cents.to_be_bytes());

    hex::encode(hasher.finalize())
}

fn hash_field(hasher: &mut Sha256, value: &str) {
    hasher.update((value.len() as u64).to_be_bytes());
    hasher.update(value.as_bytes());
}

fn hash_optional_field(hasher: &mut Sha256, value: Option<&str>) {
    match value {
        Some(value) => {
            hasher.update([1]);
            hash_field(hasher, value);
        }
        None => hasher.update([0]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::contracts::TaxProfile;

    fn sample_seller() -> SellerProfile {
        SellerProfile {
            id: "seller-1".into(),
            name: "Vardenis Pavardenis".into(),
            code: "123456789".into(),
            address: "Vilniaus g. 1, Vilnius".into(),
            iban: "LT123456789012345678".into(),
            bank_name: "Swedbank".into(),
            email: "vardenis@example.lt".into(),
            phone: "+37060000000".into(),
            logo_data_url: None,
            is_active: true,
            created_at: "2026-08-26T00:00:00Z".into(),
            updated_at: "2026-08-26T00:00:00Z".into(),
            default_hourly_rate_cents: None,
            is_health_insured: true,
            income_recognition: "cash".into(),
            tax_profile: TaxProfile::default(),
        }
    }

    fn sample_client() -> Client {
        Client {
            id: "client-1".into(),
            client_type: "company".into(),
            name: "UAB Klientas".into(),
            code: Some("987654321".into()),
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

        let res_due_before_issue = validate_for_issue(
            &seller,
            &client,
            &items,
            "2026-08-26",
            "2026-08-26",
            "2026-08-25",
        );
        assert!(matches!(res_due_before_issue, Err(AppError::Validation(msg)) if msg.contains("Apmokėjimo terminas negali būti ankstesnis")));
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
        }];
        assert!(validate_for_issue(&seller, &client, &items_zero_qty, "2026-08-26", "2026-08-26", "2026-09-09").is_err());

        // Neigiamas kiekis
        let items_neg_qty = vec![InvoiceItemInput {
            id: None,
            description: "Test".into(),
            unit: "vnt.".into(),
            quantity_micros: -1_000_000,
            unit_price_cents: 100,
        }];
        assert!(validate_for_issue(&seller, &client, &items_neg_qty, "2026-08-26", "2026-08-26", "2026-09-09").is_err());

        // Neigiama kaina
        let items_neg_price = vec![InvoiceItemInput {
            id: None,
            description: "Test".into(),
            unit: "vnt.".into(),
            quantity_micros: 1_000_000,
            unit_price_cents: -50,
        }];
        assert!(validate_for_issue(&seller, &client, &items_neg_price, "2026-08-26", "2026-08-26", "2026-09-09").is_err());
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
            subtotal_cents: 5000,
            total_cents: 5000,
        }];
        let hash1 = compute_canonical_hash(
            "SF-0001", "2026-08-26", "2026-08-26", "2026-09-09",
            Some("Pastabos"), Some("Pavedimu"), "{}", "{}", &items, 5000, 5000,
        );
        let hash2 = compute_canonical_hash(
            "SF-0001", "2026-08-26", "2026-08-26", "2026-09-09",
            Some("Pastabos"), Some("Pavedimu"), "{}", "{}", &items, 5000, 5000,
        );
        let hash3 = compute_canonical_hash(
            "SF-0002", "2026-08-26", "2026-08-26", "2026-09-09",
            Some("Pastabos"), Some("Pavedimu"), "{}", "{}", &items, 5000, 5000,
        );
        let hash4 = compute_canonical_hash(
            "SF-0001", "2026-08-26", "2026-08-27", "2026-09-09",
            Some("Pastabos"), Some("Pavedimu"), "{}", "{}", &items, 5000, 5000,
        );
        let hash5 = compute_canonical_hash(
            "SF-0001", "2026-08-26", "2026-08-26", "2026-09-10",
            Some("Pastabos"), Some("Pavedimu"), "{}", "{}", &items, 5000, 5000,
        );
        let hash6 = compute_canonical_hash(
            "SF-0001", "2026-08-26", "2026-08-26", "2026-09-09",
            Some("Kitos pastabos"), Some("Pavedimu"), "{}", "{}", &items, 5000, 5000,
        );
        let hash7 = compute_canonical_hash(
            "SF-0001", "2026-08-26", "2026-08-26", "2026-09-09",
            Some("Pastabos"), Some("Grynais"), "{}", "{}", &items, 5000, 5000,
        );
        let mut items_with_other_unit = items.clone();
        items_with_other_unit[0].unit = "vnt.".into();
        let hash8 = compute_canonical_hash(
            "SF-0001", "2026-08-26", "2026-08-26", "2026-09-09",
            Some("Pastabos"), Some("Pavedimu"), "{}", "{}", &items_with_other_unit, 5000, 5000,
        );
        assert_eq!(hash1, hash2);
        assert_ne!(hash1, hash3);
        assert_ne!(hash1, hash4);
        assert_ne!(hash1, hash5);
        assert_ne!(hash1, hash6);
        assert_ne!(hash1, hash7);
        assert_ne!(hash1, hash8);
    }

    #[test]
    fn test_validate_for_issue_company_code_requirement() {
        let seller = sample_seller();
        let mut client = sample_client();
        let items = sample_items();

        client.client_type = "company".into();
        client.code = None;
        assert!(validate_for_issue(&seller, &client, &items, "2026-08-26", "2026-08-26", "2026-09-09").is_err());

        client.code = Some("   ".into());
        assert!(validate_for_issue(&seller, &client, &items, "2026-08-26", "2026-08-26", "2026-09-09").is_err());

        client.code = Some("123456789".into());
        assert!(validate_for_issue(&seller, &client, &items, "2026-08-26", "2026-08-26", "2026-09-09").is_ok());

        client.client_type = "individual".into();
        client.code = None;
        assert!(validate_for_issue(&seller, &client, &items, "2026-08-26", "2026-08-26", "2026-09-09").is_ok());
    }
}
