use crate::domain::contracts::InvoiceDetail;
use crate::domain::money::{amount_in_words_lt, format_money_eur, format_quantity};
use crate::error::AppError;
use crate::pdf::fonts::load_bundled_font_family;
use genpdf::elements::{Break, FrameCellDecorator, LinearLayout, Paragraph, TableLayout};
use genpdf::style::{Color, Style, StyledString};
use genpdf::{Alignment, Document, Element as _, Margins, SimplePageDecorator};
use sha2::{Digest, Sha256};
use std::io::Cursor;

pub fn render_invoice_pdf(detail: &InvoiceDetail) -> Result<(Vec<u8>, String), AppError> {
    let font_family = load_bundled_font_family()
        .map_err(|e| AppError::Pdf(format!("Nepavyko užkrauti šriftų: {}", e)))?;

    let mut doc = Document::new(font_family);
    doc.set_title(format!(
        "Sąskaita faktūra {}",
        detail.invoice.full_number.as_deref().unwrap_or("")
    ));
    doc.set_minimal_conformance();
    doc.set_line_spacing(1.2);
    doc.set_paper_size(genpdf::PaperSize::A4);

    let mut decorator = SimplePageDecorator::new();
    decorator.set_margins(Margins::trbl(15, 15, 15, 15));
    doc.set_page_decorator(decorator);

    // Titulinis tekstas
    let doc_title = if detail.invoice.kind == "credit_note" {
        "KREDITINĖ SĄSKAITA FAKTŪRA"
    } else if let Some(ref s) = detail.seller {
        if s.is_vat_payer {
            "PVM SĄSKAITA FAKTŪRA"
        } else {
            "SĄSKAITA FAKTŪRA"
        }
    } else {
        "SĄSKAITA FAKTŪRA"
    };

    let full_num = detail.invoice.full_number.as_deref().unwrap_or("-");

    let mut title_p = Paragraph::default();
    title_p.push(StyledString::new(
        doc_title,
        Style::new().bold().with_font_size(16),
    ));
    title_p.set_alignment(Alignment::Center);
    doc.push(title_p);

    let mut num_p = Paragraph::default();
    num_p.push(StyledString::new(
        format!("Serija ir Nr.: {}", full_num),
        Style::new().bold().with_font_size(12),
    ));
    num_p.set_alignment(Alignment::Center);
    doc.push(num_p);

    let mut dates_p = Paragraph::default();
    dates_p.push(StyledString::new(
        format!(
            "Išrašymo data: {}   |   Suteikimo data: {}   |   Terminas: {}",
            detail.invoice.issue_date, detail.invoice.service_date, detail.invoice.due_date
        ),
        Style::new()
            .with_font_size(9)
            .with_color(Color::Rgb(100, 100, 100)),
    ));
    dates_p.set_alignment(Alignment::Center);
    doc.push(dates_p);

    doc.push(Break::new(1.0));

    // Pardavėjo ir Pirkėjo lentelė (2 stulpeliai)
    let mut party_table = TableLayout::new(vec![1, 1]);
    party_table.set_cell_decorator(FrameCellDecorator::new(false, false, false));

    let seller = detail.seller.as_ref();
    let client = detail.client.as_ref();

    let mut seller_box = LinearLayout::vertical();
    seller_box.push(Paragraph::new(StyledString::new(
        "PARDAVĖJAS:",
        Style::new().bold().with_font_size(10),
    )));
    if let Some(s) = seller {
        seller_box.push(Paragraph::new(StyledString::new(
            &s.name,
            Style::new().bold().with_font_size(10),
        )));
        seller_box.push(Paragraph::new(StyledString::new(
            format!("Kodas: {}", s.code),
            Style::new().with_font_size(9),
        )));
        if let Some(ref vat) = s.vat_code {
            if !vat.is_empty() {
                seller_box.push(Paragraph::new(StyledString::new(
                    format!("PVM kodas: {}", vat),
                    Style::new().with_font_size(9),
                )));
            }
        }
        seller_box.push(Paragraph::new(StyledString::new(
            format!("Adresas: {}", s.address),
            Style::new().with_font_size(9),
        )));
        seller_box.push(Paragraph::new(StyledString::new(
            format!("IBAN: {}", s.iban),
            Style::new().bold().with_font_size(9),
        )));
        seller_box.push(Paragraph::new(StyledString::new(
            format!("Bankas: {}", s.bank_name),
            Style::new().with_font_size(9),
        )));
        if !s.email.is_empty() {
            seller_box.push(Paragraph::new(StyledString::new(
                format!("El. p.: {}", s.email),
                Style::new().with_font_size(9),
            )));
        }
    }

    let mut client_box = LinearLayout::vertical();
    client_box.push(Paragraph::new(StyledString::new(
        "PIRKĖJAS:",
        Style::new().bold().with_font_size(10),
    )));
    if let Some(c) = client {
        client_box.push(Paragraph::new(StyledString::new(
            &c.name,
            Style::new().bold().with_font_size(10),
        )));
        if let Some(ref code) = c.code {
            if !code.is_empty() {
                client_box.push(Paragraph::new(StyledString::new(
                    format!("Kodas: {}", code),
                    Style::new().with_font_size(9),
                )));
            }
        }
        if let Some(ref vat) = c.vat_code {
            if !vat.is_empty() {
                client_box.push(Paragraph::new(StyledString::new(
                    format!("PVM kodas: {}", vat),
                    Style::new().with_font_size(9),
                )));
            }
        }
        client_box.push(Paragraph::new(StyledString::new(
            format!("Adresas: {}", c.address),
            Style::new().with_font_size(9),
        )));
        if let Some(ref email) = c.email {
            if !email.is_empty() {
                client_box.push(Paragraph::new(StyledString::new(
                    format!("El. p.: {}", email),
                    Style::new().with_font_size(9),
                )));
            }
        }
    }

    let mut row = party_table.row();
    row.push_element(seller_box);
    row.push_element(client_box);
    row.push()
        .map_err(|e| AppError::Pdf(format!("Klaida kuriant šalių lentelę: {}", e)))?;
    doc.push(party_table);

    doc.push(Break::new(1.0));

    // Eilučių lentelė
    let mut items_table = TableLayout::new(vec![1, 6, 2, 2, 3, 2, 3, 3]);
    items_table.set_cell_decorator(FrameCellDecorator::new(true, true, false));

    // Header
    let mut header_row = items_table.row();
    let cell_padding = Margins::trbl(1.5, 1.5, 1.5, 1.5);
    header_row.push_element(
        Paragraph::new(StyledString::new(
            "Nr.",
            Style::new().bold().with_font_size(8),
        ))
        .padded(cell_padding),
    );
    header_row.push_element(
        Paragraph::new(StyledString::new(
            "Prekės / Paslaugos aprašymas",
            Style::new().bold().with_font_size(8),
        ))
        .padded(cell_padding),
    );
    header_row.push_element(
        Paragraph::new(StyledString::new(
            "Mato vnt.",
            Style::new().bold().with_font_size(8),
        ))
        .padded(cell_padding),
    );
    header_row.push_element(
        Paragraph::new(StyledString::new(
            "Kiekis",
            Style::new().bold().with_font_size(8),
        ))
        .padded(cell_padding),
    );
    header_row.push_element(
        Paragraph::new(StyledString::new(
            "Kaina be PVM",
            Style::new().bold().with_font_size(8),
        ))
        .padded(cell_padding),
    );
    header_row.push_element(
        Paragraph::new(StyledString::new(
            "PVM %",
            Style::new().bold().with_font_size(8),
        ))
        .padded(cell_padding),
    );
    header_row.push_element(
        Paragraph::new(StyledString::new(
            "PVM suma",
            Style::new().bold().with_font_size(8),
        ))
        .padded(cell_padding),
    );
    header_row.push_element(
        Paragraph::new(StyledString::new(
            "Bendra suma",
            Style::new().bold().with_font_size(8),
        ))
        .padded(cell_padding),
    );
    header_row
        .push()
        .map_err(|e| AppError::Pdf(format!("Lentelės klaida: {}", e)))?;

    // Items
    for (idx, item) in detail.items.iter().enumerate() {
        let mut item_row = items_table.row();
        item_row.push_element(
            Paragraph::new(StyledString::new(
                format!("{}", idx + 1),
                Style::new().with_font_size(8),
            ))
            .padded(cell_padding),
        );
        item_row.push_element(
            Paragraph::new(StyledString::new(
                &item.description,
                Style::new().with_font_size(8),
            ))
            .padded(cell_padding),
        );
        item_row.push_element(
            Paragraph::new(StyledString::new(
                &item.unit,
                Style::new().with_font_size(8),
            ))
            .padded(cell_padding),
        );
        item_row.push_element(
            Paragraph::new(StyledString::new(
                format_quantity(item.quantity_micros),
                Style::new().with_font_size(8),
            ))
            .padded(cell_padding),
        );
        item_row.push_element(
            Paragraph::new(StyledString::new(
                format_money_eur(item.unit_price_cents),
                Style::new().with_font_size(8),
            ))
            .padded(cell_padding),
        );
        item_row.push_element(
            Paragraph::new(StyledString::new(
                format!("{}%", item.tax_rate_basis_points / 100),
                Style::new().with_font_size(8),
            ))
            .padded(cell_padding),
        );
        item_row.push_element(
            Paragraph::new(StyledString::new(
                format_money_eur(item.tax_cents),
                Style::new().with_font_size(8),
            ))
            .padded(cell_padding),
        );
        item_row.push_element(
            Paragraph::new(StyledString::new(
                format_money_eur(item.total_cents),
                Style::new().bold().with_font_size(8),
            ))
            .padded(cell_padding),
        );
        item_row
            .push()
            .map_err(|e| AppError::Pdf(format!("Lentelės klaida: {}", e)))?;
    }

    doc.push(items_table);
    doc.push(Break::new(0.5));

    // Totals blokas dešinėje pusėje
    let mut totals_table = TableLayout::new(vec![5, 3]);
    totals_table.set_cell_decorator(FrameCellDecorator::new(false, false, false));

    let mut row_sub = totals_table.row();
    row_sub.push_element(Paragraph::new(StyledString::new(
        "Suma be PVM:",
        Style::new().bold().with_font_size(9),
    )));
    row_sub.push_element(Paragraph::new(StyledString::new(
        format_money_eur(detail.invoice.subtotal_cents),
        Style::new().with_font_size(9),
    )));
    row_sub.push().unwrap();

    let mut row_tax = totals_table.row();
    row_tax.push_element(Paragraph::new(StyledString::new(
        "PVM suma:",
        Style::new().bold().with_font_size(9),
    )));
    row_tax.push_element(Paragraph::new(StyledString::new(
        format_money_eur(detail.invoice.tax_cents),
        Style::new().with_font_size(9),
    )));
    row_tax.push().unwrap();

    let mut row_tot = totals_table.row();
    row_tot.push_element(Paragraph::new(StyledString::new(
        "BENDRA MOKĖTINA SUMA:",
        Style::new().bold().with_font_size(11),
    )));
    row_tot.push_element(Paragraph::new(StyledString::new(
        format_money_eur(detail.invoice.total_cents),
        Style::new().bold().with_font_size(11),
    )));
    row_tot.push().unwrap();

    doc.push(totals_table);
    doc.push(Break::new(0.5));

    // Suma žodžiais
    let words = amount_in_words_lt(detail.invoice.total_cents);
    let mut words_p = Paragraph::default();
    words_p.push(StyledString::new(
        "Suma žodžiais: ",
        Style::new().bold().with_font_size(9),
    ));
    words_p.push(StyledString::new(
        words,
        Style::new().italic().with_font_size(9),
    ));
    doc.push(words_p);

    // Teisinės nuorodos / PVM pagrindas iš tax_snapshot_json
    let mut legal_refs: Vec<String> = Vec::new();
    if let Some(ref tax_json) = detail.invoice.tax_snapshot_json {
        if let Ok(tax_profiles) =
            serde_json::from_str::<Vec<crate::domain::contracts::TaxProfile>>(tax_json)
        {
            let used_profile_ids: std::collections::HashSet<_> = detail
                .items
                .iter()
                .filter_map(|it| it.tax_profile_id.as_ref())
                .collect();
            let used_rates: std::collections::HashSet<_> = detail
                .items
                .iter()
                .map(|it| it.tax_rate_basis_points)
                .collect();
            for tp in &tax_profiles {
                if used_profile_ids.contains(&tp.id) || used_rates.contains(&tp.rate_basis_points) {
                    if let Some(ref lr) = tp.legal_reference {
                        let trimmed = lr.trim();
                        if !trimmed.is_empty() && !legal_refs.contains(&trimmed.to_string()) {
                            legal_refs.push(trimmed.to_string());
                        }
                    }
                }
            }
        }
    }
    if !legal_refs.is_empty() {
        doc.push(Break::new(0.3));
        let mut lr_p = Paragraph::default();
        lr_p.push(StyledString::new(
            "PVM taikymo pagrindas / Teisinė nuoroda: ",
            Style::new().bold().with_font_size(8),
        ));
        lr_p.push(StyledString::new(
            legal_refs.join("; "),
            Style::new().italic().with_font_size(8),
        ));
        doc.push(lr_p);
    }

    if let Some(ref notes) = detail.invoice.notes {
        if !notes.trim().is_empty() {
            doc.push(Break::new(0.3));
            let mut notes_p = Paragraph::default();
            notes_p.push(StyledString::new(
                "Pastabos: ",
                Style::new().bold().with_font_size(8),
            ));
            notes_p.push(StyledString::new(notes, Style::new().with_font_size(8)));
            doc.push(notes_p);
        }
    }

    // Render to buffer
    let mut buffer = Cursor::new(Vec::new());
    doc.render(&mut buffer)
        .map_err(|e| AppError::Pdf(format!("Klaida generuojant PDF: {}", e)))?;

    let pdf_bytes = buffer.into_inner();

    let mut hasher = Sha256::new();
    hasher.update(&pdf_bytes);
    let sha256_hex = hex::encode(hasher.finalize());

    Ok((pdf_bytes, sha256_hex))
}
