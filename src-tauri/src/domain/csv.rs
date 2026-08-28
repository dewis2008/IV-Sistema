use crate::domain::contracts::{Client, Invoice};

pub fn escape_csv_field(field: &str) -> String {
    let trimmed = field.trim_start();
    let is_formula = field.starts_with(['=', '+', '-', '@', '\t', '\r'])
        || trimmed.starts_with(['=', '+', '-', '@', '\t', '\r']);

    let sanitized = if is_formula {
        format!("'{field}")
    } else {
        field.to_string()
    };

    let needs_quotes = sanitized.contains(',')
        || sanitized.contains('"')
        || sanitized.contains('\n')
        || sanitized.contains('\r');

    if needs_quotes {
        let escaped = sanitized.replace('"', "\"\"");
        format!("\"{escaped}\"")
    } else {
        sanitized
    }
}

pub fn format_cents_for_csv(cents: i64) -> String {
    let is_negative = cents < 0;
    let abs_cents = cents.abs();
    let euros = abs_cents / 100;
    let rem = abs_cents % 100;
    let prefix = if is_negative { "-" } else { "" };
    format!("{}{}.{:02}", prefix, euros, rem)
}

fn payment_status_lt(status: &str) -> &str {
    match status {
        "unpaid" => "Neapmokėta",
        "partial" => "Dalinai apmokėta",
        "paid" => "Apmokėta",
        "overdue" => "Pradelsta",
        "credited" => "Kredituota",
        _ => status,
    }
}

pub fn export_invoices_to_csv(invoices: &[Invoice]) -> String {
    let mut out = String::new();
    // UTF-8 BOM
    out.push('\u{FEFF}');

    // Header
    out.push_str("Tipas,Dokumento Nr.,Serija,Numeris,Būsena,Išrašymo data,Paslaugos data,Terminas,Suma (€),Apmokėta (€),Apmokėjimo būsena,Pastabos\n");

    for inv in invoices {
        let row = format!(
            "{},{},{},{},{},{},{},{},{},{},{},{}\n",
            escape_csv_field(if inv.kind == "credit_note" {
                "Kreditinė"
            } else {
                "Sąskaita"
            }),
            escape_csv_field(inv.full_number.as_deref().unwrap_or("")),
            escape_csv_field(inv.series.as_deref().unwrap_or("")),
            inv.number.map(|n| n.to_string()).unwrap_or_default(),
            escape_csv_field(if inv.status == "issued" {
                "Išrašyta"
            } else {
                "Juodraštis"
            }),
            escape_csv_field(&inv.issue_date),
            escape_csv_field(&inv.service_date),
            escape_csv_field(&inv.due_date),
            format_cents_for_csv(inv.total_cents),
            format_cents_for_csv(inv.paid_cents),
            escape_csv_field(payment_status_lt(&inv.payment_status)),
            escape_csv_field(inv.notes.as_deref().unwrap_or(""))
        );
        out.push_str(&row);
    }

    out
}

pub fn export_clients_to_csv(clients: &[Client]) -> String {
    let mut out = String::new();
    out.push('\u{FEFF}');
    out.push_str(
        "Pavadinimas / Vardas,Tipas,Kodas,Adresas,El. paštas,Telefonas,Archyvuotas,Pastabos\n",
    );

    for c in clients {
        let row = format!(
            "{},{},{},{},{},{},{},{}\n",
            escape_csv_field(&c.name),
            escape_csv_field(if c.client_type == "company" {
                "Juridinis"
            } else {
                "Fizinis"
            }),
            escape_csv_field(c.code.as_deref().unwrap_or("")),
            escape_csv_field(&c.address),
            escape_csv_field(c.email.as_deref().unwrap_or("")),
            escape_csv_field(c.phone.as_deref().unwrap_or("")),
            if c.is_archived { "Taip" } else { "Ne" },
            escape_csv_field(c.notes.as_deref().unwrap_or(""))
        );
        out.push_str(&row);
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_escape_csv_field() {
        assert_eq!(escape_csv_field("Paprastas"), "Paprastas");
        assert_eq!(escape_csv_field("Su,kableliu"), "\"Su,kableliu\"");
        assert_eq!(escape_csv_field("Su \"kabučių\""), "\"Su \"\"kabučių\"\"\"");
    }

    #[test]
    fn test_escape_csv_formula_injection() {
        assert_eq!(escape_csv_field("=1+1"), "'=1+1");
        assert_eq!(escape_csv_field(" =SUM(A1)"), "' =SUM(A1)");
        assert_eq!(escape_csv_field("+37060000000"), "'+37060000000");
        assert_eq!(escape_csv_field("-100"), "'-100");
        assert_eq!(escape_csv_field("@SUM(B1:B5)"), "'@SUM(B1:B5)");
        assert_eq!(escape_csv_field("\tcmd"), "'\tcmd");
        assert_eq!(escape_csv_field("=cmd,'test'"), "\"'=cmd,'test'\"");
    }

    #[test]
    fn test_format_cents_for_csv() {
        assert_eq!(format_cents_for_csv(10050), "100.50");
        assert_eq!(format_cents_for_csv(0), "0.00");
        assert_eq!(format_cents_for_csv(-420), "-4.20");
    }

    #[test]
    fn test_payment_status_lt() {
        assert_eq!(payment_status_lt("paid"), "Apmokėta");
        assert_eq!(payment_status_lt("partial"), "Dalinai apmokėta");
        assert_eq!(payment_status_lt("overdue"), "Pradelsta");
        assert_eq!(payment_status_lt("unpaid"), "Neapmokėta");
        assert_eq!(payment_status_lt("credited"), "Kredituota");
    }
}
