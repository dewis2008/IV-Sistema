use std::path::Path;

use chrono::{Datelike, NaiveDate};
use rust_xlsxwriter::{
    Color, ExcelDateTime, Format, FormatAlign, FormatBorder, Workbook, Worksheet, XlsxError,
};

use crate::domain::contracts::{Client, Invoice};

const HEADER_COLOR: Color = Color::RGB(0x1D4ED8);

fn payment_status_lt(status: &str) -> &str {
    match status {
        "unpaid" => "Neapmokėta",
        "partial" => "Dalinai apmokėta",
        "paid" => "Apmokėta",
        "overdue" => "Pradelsta",
        "credited" => "Kredituota",
        _ => "Nežinoma",
    }
}

fn invoice_type_lt(kind: &str) -> &str {
    if kind == "credit_note" {
        "Kreditinė sąskaita"
    } else {
        "Sąskaita"
    }
}

fn client_type_lt(client_type: &str) -> &str {
    if client_type == "company" {
        "Juridinis asmuo"
    } else {
        "Fizinis asmuo"
    }
}

fn header_format() -> Format {
    Format::new()
        .set_bold()
        .set_font_color(Color::White)
        .set_background_color(HEADER_COLOR)
        .set_align(FormatAlign::Center)
        .set_align(FormatAlign::VerticalCenter)
        .set_text_wrap()
        .set_border(FormatBorder::Thin)
}

fn text_format() -> Format {
    Format::new()
        .set_align(FormatAlign::VerticalCenter)
        .set_border(FormatBorder::Thin)
}

fn wrapped_text_format() -> Format {
    text_format().set_text_wrap()
}

fn date_format() -> Format {
    text_format().set_num_format("yyyy:mm:dd")
}

fn money_format() -> Format {
    text_format()
        .set_num_format("#,##0.00 \"€\"")
        .set_align(FormatAlign::Right)
}

fn number_format() -> Format {
    text_format().set_align(FormatAlign::Right)
}

fn add_header(worksheet: &mut Worksheet, headers: &[&str]) -> Result<(), XlsxError> {
    let format = header_format();
    for (column, header) in headers.iter().enumerate() {
        worksheet.write_string_with_format(0, column as u16, *header, &format)?;
    }
    worksheet.set_row_height(0, 32)?;
    worksheet.set_freeze_panes(1, 0)?;
    Ok(())
}

fn write_date(
    worksheet: &mut Worksheet,
    row: u32,
    column: u16,
    value: &str,
    format: &Format,
) -> Result<(), XlsxError> {
    match NaiveDate::parse_from_str(value, "%Y-%m-%d") {
        Ok(date) => {
            let datetime =
                ExcelDateTime::from_ymd(date.year() as u16, date.month() as u8, date.day() as u8)?;
            worksheet
                .write_datetime_with_format(row, column, &datetime, format)
                .map(|_| ())
        }
        Err(_) => worksheet
            .write_string_with_format(row, column, value, format)
            .map(|_| ()),
    }
}

pub fn export_invoices_to_xlsx(invoices: &[Invoice], path: &Path) -> Result<(), XlsxError> {
    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();
    worksheet.set_name("Sąskaitos")?;

    let headers = [
        "Tipas",
        "Dokumento numeris",
        "Serija",
        "Numeris",
        "Būsena",
        "Išrašymo data",
        "Paslaugos data",
        "Apmokėjimo terminas",
        "Suma, €",
        "Apmokėta, €",
        "Apmokėjimo būsena",
        "Pastabos",
    ];
    add_header(worksheet, &headers)?;

    for (index, invoice) in invoices.iter().enumerate() {
        let row = index as u32 + 1;
        let text = text_format();
        worksheet.write_string_with_format(row, 0, invoice_type_lt(&invoice.kind), &text)?;
        worksheet.write_string_with_format(
            row,
            1,
            invoice.full_number.as_deref().unwrap_or(""),
            &text,
        )?;
        worksheet.write_string_with_format(
            row,
            2,
            invoice.series.as_deref().unwrap_or(""),
            &text,
        )?;
        if let Some(number) = invoice.number {
            worksheet.write_number_with_format(row, 3, number as f64, &number_format())?;
        }
        worksheet.write_string_with_format(
            row,
            4,
            if invoice.status == "issued" {
                "Išrašyta"
            } else {
                "Juodraštis"
            },
            &text,
        )?;
        let dates = date_format();
        write_date(worksheet, row, 5, &invoice.issue_date, &dates)?;
        write_date(worksheet, row, 6, &invoice.service_date, &dates)?;
        write_date(worksheet, row, 7, &invoice.due_date, &dates)?;
        let money = money_format();
        worksheet.write_number_with_format(row, 8, invoice.total_cents as f64 / 100.0, &money)?;
        worksheet.write_number_with_format(row, 9, invoice.paid_cents as f64 / 100.0, &money)?;
        worksheet.write_string_with_format(
            row,
            10,
            payment_status_lt(&invoice.payment_status),
            &text,
        )?;
        worksheet.write_string_with_format(
            row,
            11,
            invoice.notes.as_deref().unwrap_or(""),
            &wrapped_text_format(),
        )?;
    }

    for (column, width) in [
        18.0, 22.0, 12.0, 10.0, 14.0, 15.0, 15.0, 20.0, 14.0, 14.0, 21.0, 34.0,
    ]
    .iter()
    .enumerate()
    {
        worksheet.set_column_width(column as u16, *width)?;
    }
    if !invoices.is_empty() {
        worksheet.autofilter(0, 0, invoices.len() as u32, (headers.len() - 1) as u16)?;
    }
    workbook.save(path)
}

pub fn export_clients_to_xlsx(clients: &[Client], path: &Path) -> Result<(), XlsxError> {
    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();
    worksheet.set_name("Klientai")?;

    let headers = [
        "Pavadinimas / vardas",
        "Tipas",
        "Įmonės / asmens kodas",
        "Adresas",
        "El. paštas",
        "Telefonas",
        "Pastabos",
    ];
    add_header(worksheet, &headers)?;

    for (index, client) in clients.iter().enumerate() {
        let row = index as u32 + 1;
        let text = text_format();
        worksheet.write_string_with_format(row, 0, &client.name, &text)?;
        worksheet.write_string_with_format(row, 1, client_type_lt(&client.client_type), &text)?;
        worksheet.write_string_with_format(row, 2, client.code.as_deref().unwrap_or(""), &text)?;
        worksheet.write_string_with_format(row, 3, &client.address, &wrapped_text_format())?;
        worksheet.write_string_with_format(row, 4, client.email.as_deref().unwrap_or(""), &text)?;
        worksheet.write_string_with_format(row, 5, client.phone.as_deref().unwrap_or(""), &text)?;
        worksheet.write_string_with_format(
            row,
            6,
            client.notes.as_deref().unwrap_or(""),
            &wrapped_text_format(),
        )?;
    }

    for (column, width) in [28.0, 18.0, 22.0, 34.0, 28.0, 18.0, 34.0]
        .iter()
        .enumerate()
    {
        worksheet.set_column_width(column as u16, *width)?;
    }
    if !clients.is_empty() {
        worksheet.autofilter(0, 0, clients.len() as u32, (headers.len() - 1) as u16)?;
    }
    workbook.save(path)
}

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::io::Read;

    use super::*;

    #[test]
    fn exported_values_are_lithuanian() {
        assert_eq!(payment_status_lt("paid"), "Apmokėta");
        assert_eq!(invoice_type_lt("credit_note"), "Kreditinė sąskaita");
        assert_eq!(client_type_lt("company"), "Juridinis asmuo");
    }

    #[test]
    fn invoice_workbook_has_localized_values_and_layout() {
        let invoice = Invoice {
            id: "invoice-1".into(),
            seller_profile_id: "seller-1".into(),
            client_id: "client-1".into(),
            series_id: Some("series-1".into()),
            kind: "invoice".into(),
            status: "issued".into(),
            series: Some("IV".into()),
            number: Some(1),
            full_number: Some("IV-0001".into()),
            issue_date: "2026-08-28".into(),
            service_date: "2026-08-28".into(),
            due_date: "2026-09-11".into(),
            subtotal_cents: 21467,
            total_cents: 21467,
            paid_cents: 21467,
            credited_cents: 0,
            payment_status: "paid".into(),
            notes: None,
            payment_terms: None,
            currency: "EUR".into(),
            original_invoice_id: None,
            seller_snapshot_json: None,
            client_snapshot_json: None,
            canonical_hash: None,
            generator_version: None,
            created_at: "2026-08-28T00:00:00Z".into(),
            updated_at: "2026-08-28T00:00:00Z".into(),
            issued_at: Some("2026-08-28T00:00:00Z".into()),
        };
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("saskaitos.xlsx");
        export_invoices_to_xlsx(&[invoice], &path).unwrap();

        let mut archive = zip::ZipArchive::new(File::open(path).unwrap()).unwrap();
        let mut shared_strings = String::new();
        archive
            .by_name("xl/sharedStrings.xml")
            .unwrap()
            .read_to_string(&mut shared_strings)
            .unwrap();
        assert!(shared_strings.contains("Dokumento numeris"));
        assert!(shared_strings.contains("Apmokėta"));

        let mut worksheet = String::new();
        archive
            .by_name("xl/worksheets/sheet1.xml")
            .unwrap()
            .read_to_string(&mut worksheet)
            .unwrap();
        assert!(worksheet.contains("width=\""));
        assert!(worksheet.contains("autoFilter"));
        assert!(worksheet.contains("pane"));

        let mut styles = String::new();
        archive
            .by_name("xl/styles.xml")
            .unwrap()
            .read_to_string(&mut styles)
            .unwrap();
        assert!(styles.contains("yyyy:mm:dd"));
    }

    #[test]
    fn client_workbook_excludes_archived_column() {
        let client = Client {
            id: "client-1".into(),
            client_type: "company".into(),
            name: "Pavyzdys, UAB".into(),
            code: None,
            address: "Vilnius".into(),
            email: None,
            phone: None,
            notes: None,
            is_archived: true,
            created_at: "2026-08-28T00:00:00Z".into(),
            updated_at: "2026-08-28T00:00:00Z".into(),
        };
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("klientai.xlsx");
        export_clients_to_xlsx(&[client], &path).unwrap();

        let mut archive = zip::ZipArchive::new(File::open(path).unwrap()).unwrap();
        let mut shared_strings = String::new();
        archive
            .by_name("xl/sharedStrings.xml")
            .unwrap()
            .read_to_string(&mut shared_strings)
            .unwrap();
        assert!(!shared_strings.contains("Archyvuotas"));
        assert!(!shared_strings.contains("Taip"));
    }
}
