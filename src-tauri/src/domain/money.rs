use crate::error::AppError;
use serde::{Deserialize, Serialize};

pub const MICROS_PER_UNIT: i64 = 1_000_000;
pub const BPS_PER_PERCENT: i64 = 100;
pub const BPS_100_PERCENT: i64 = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineCalculation {
    pub quantity_micros: i64,
    pub unit_price_cents: i64,
    pub tax_rate_basis_points: i64,
    pub subtotal_cents: i64,
    pub tax_cents: i64,
    pub total_cents: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentTotals {
    pub subtotal_cents: i64,
    pub tax_cents: i64,
    pub total_cents: i64,
}

/// Apskaičiuoja eilutės subtotal su apvalinimu half-up iki cento
pub fn calculate_line_subtotal(quantity_micros: i64, unit_price_cents: i64) -> i64 {
    let product = (quantity_micros as i128) * (unit_price_cents as i128);
    let half = MICROS_PER_UNIT as i128 / 2;
    let rounded = if product >= 0 {
        (product + half) / (MICROS_PER_UNIT as i128)
    } else {
        (product - half) / (MICROS_PER_UNIT as i128)
    };
    rounded as i64
}

/// Apskaičiuoja eilutės PVM sumą su apvalinimu half-up iki cento
pub fn calculate_line_tax(subtotal_cents: i64, tax_rate_basis_points: i64) -> i64 {
    if tax_rate_basis_points == 0 || subtotal_cents == 0 {
        return 0;
    }
    let product = (subtotal_cents as i128) * (tax_rate_basis_points as i128);
    let half = BPS_100_PERCENT as i128 / 2;
    let rounded = if product >= 0 {
        (product + half) / (BPS_100_PERCENT as i128)
    } else {
        (product - half) / (BPS_100_PERCENT as i128)
    };
    rounded as i64
}

/// Apskaičiuoja pilną eilutės kalkuliaciją
pub fn calculate_line(
    quantity_micros: i64,
    unit_price_cents: i64,
    tax_rate_basis_points: i64,
) -> LineCalculation {
    let subtotal_cents = calculate_line_subtotal(quantity_micros, unit_price_cents);
    let tax_cents = calculate_line_tax(subtotal_cents, tax_rate_basis_points);
    let total_cents = subtotal_cents + tax_cents;

    LineCalculation {
        quantity_micros,
        unit_price_cents,
        tax_rate_basis_points,
        subtotal_cents,
        tax_cents,
        total_cents,
    }
}

/// Apskaičiuoja bendras dokumento sumas iš visų eilučių
pub fn calculate_document_totals(lines: &[LineCalculation]) -> DocumentTotals {
    let mut subtotal_cents: i64 = 0;
    let mut tax_cents: i64 = 0;

    for line in lines {
        subtotal_cents = subtotal_cents.saturating_add(line.subtotal_cents);
        tax_cents = tax_cents.saturating_add(line.tax_cents);
    }

    let total_cents = subtotal_cents.saturating_add(tax_cents);

    DocumentTotals {
        subtotal_cents,
        tax_cents,
        total_cents,
    }
}

/// Formatuoja centus į EUR valiutos eilutę (pvz., 123456 -> "1 234,56 €")
pub fn format_money_eur(cents: i64) -> String {
    let is_negative = cents < 0;
    let abs_cents = cents.abs();
    let euros = abs_cents / 100;
    let remainder = abs_cents % 100;

    let euros_str = euros.to_string();
    let mut formatted_euros = String::new();
    let chars: Vec<char> = euros_str.chars().collect();
    let len = chars.len();

    for (i, &ch) in chars.iter().enumerate() {
        if i > 0 && (len - i).is_multiple_of(3) {
            formatted_euros.push(' ');
        }
        formatted_euros.push(ch);
    }

    let prefix = if is_negative { "-" } else { "" };
    format!("{}{},{:02} €", prefix, formatted_euros, remainder)
}

/// Formatuoja mikrovienetus į dešimtainę eilutę (pvz., 1_500_000 -> "1.5", 1_000_000 -> "1")
pub fn format_quantity(quantity_micros: i64) -> String {
    let is_negative = quantity_micros < 0;
    let abs_q = quantity_micros.abs();
    let whole = abs_q / MICROS_PER_UNIT;
    let frac = abs_q % MICROS_PER_UNIT;

    let prefix = if is_negative { "-" } else { "" };
    if frac == 0 {
        format!("{}{}", prefix, whole)
    } else {
        let frac_str = format!("{:06}", frac);
        let trimmed = frac_str.trim_end_matches('0');
        format!("{}{}.{}", prefix, whole, trimmed)
    }
}

/// Paverčia dešimtainę eilutę į mikrovienetus
pub fn parse_quantity_micros(input: &str) -> Result<i64, AppError> {
    let trimmed = input.trim().replace(',', ".");
    if trimmed.is_empty() {
        return Err(AppError::Validation("Kiekis negali būti tuščias".into()));
    }
    let parts: Vec<&str> = trimmed.split('.').collect();
    if parts.len() > 2 {
        return Err(AppError::Validation("Neteisingas kiekio formatas".into()));
    }

    let is_negative = parts[0].starts_with('-');
    let whole_str = parts[0].trim_start_matches('-');
    let whole: i64 = if whole_str.is_empty() {
        0
    } else {
        whole_str
            .parse()
            .map_err(|_| AppError::Validation("Neteisingas kiekio skaičius".into()))?
    };

    let frac: i64 = if parts.len() == 2 {
        let f = parts[1];
        if f.len() > 6 {
            return Err(AppError::Validation(
                "Kiekis gali turėti ne daugiau kaip 6 skaitmenis po kablelio".into(),
            ));
        }
        let padded = format!("{:0<6}", f);
        padded
            .parse()
            .map_err(|_| AppError::Validation("Neteisinga trupmeninė dalis".into()))?
    } else {
        0
    };

    let total = whole
        .checked_mul(MICROS_PER_UNIT)
        .and_then(|w| w.checked_add(frac))
        .ok_or_else(|| AppError::Validation("Kiekis viršija leistinas ribas".into()))?;

    Ok(if is_negative { -total } else { total })
}

/// Paverčia EUR dešimtainę eilutę (pvz., "12.34" arba "12,34") į centus
pub fn parse_money_cents(input: &str) -> Result<i64, AppError> {
    let trimmed = input.trim().replace(' ', "").replace(',', ".");
    if trimmed.is_empty() {
        return Err(AppError::Validation("Suma negali būti tuščia".into()));
    }
    let parts: Vec<&str> = trimmed.split('.').collect();
    if parts.len() > 2 {
        return Err(AppError::Validation("Neteisingas sumos formatas".into()));
    }

    let is_negative = parts[0].starts_with('-');
    let whole_str = parts[0].trim_start_matches('-');
    let whole: i64 = if whole_str.is_empty() {
        0
    } else {
        whole_str
            .parse()
            .map_err(|_| AppError::Validation("Neteisinga sveikoji dalis".into()))?
    };

    let cents: i64 = if parts.len() == 2 {
        let f = parts[1];
        if f.len() == 1 {
            f.parse::<i64>().unwrap() * 10
        } else if f.len() == 2 {
            f.parse::<i64>().map_err(|_| AppError::Validation("Neteisingi centai".into()))?
        } else {
            return Err(AppError::Validation(
                "Suma gali turėti tik 2 skaitmenis po kablelio".into(),
            ));
        }
    } else {
        0
    };

    let total = whole
        .checked_mul(100)
        .and_then(|w| w.checked_add(cents))
        .ok_or_else(|| AppError::Validation("Suma viršija leistinas ribas".into()))?;

    Ok(if is_negative { -total } else { total })
}

/// Paverčia sumą į lietuvišką tekstą žodžiais (pvz., 125,50 € -> "Vienas šimtas dvidešimt penki eurai 50 ct")
pub fn amount_in_words_lt(cents: i64) -> String {
    if cents == 0 {
        return "Nulis eurų 00 ct".to_string();
    }

    let is_negative = cents < 0;
    let abs_cents = cents.abs();
    let euros = abs_cents / 100;
    let remainder = abs_cents % 100;

    let euros_words = if euros == 0 {
        "nulis eurų".to_string()
    } else {
        let words = number_to_words_lt(euros);
        let form = get_currency_form(euros);
        format!("{} {}", words, form)
    };

    let mut result = if is_negative {
        format!("minus {}", euros_words)
    } else {
        euros_words
    };

    // Pirmoji raidė didžioji
    if let Some(first_char) = result.chars().next() {
        let mut chars = result.chars();
        chars.next();
        result = format!("{}{}", first_char.to_uppercase(), chars.as_str());
    }

    format!("{} {:02} ct", result, remainder)
}

fn get_currency_form(n: i64) -> &'static str {
    let last_two = n % 100;
    let last_one = n % 10;
    if (11..=19).contains(&last_two) {
        "eurų"
    } else if last_one == 1 {
        "euras"
    } else if (2..=9).contains(&last_one) {
        "eurai"
    } else {
        "eurų"
    }
}

fn number_to_words_lt(n: i64) -> String {
    if n == 0 {
        return "nulis".to_string();
    }

    let ones = [
        "", "vienas", "du", "trys", "keturi", "penki", "šeši", "septyni", "aštuoni", "devyni",
    ];
    let teens = [
        "dešimt", "vienuolika", "dvylika", "trylika", "keturiolika", "penkiolika",
        "šešiolika", "septyniolika", "aštuoniolika", "devyniolika",
    ];
    let tens = [
        "", "dešimt", "dvidešimt", "trisdešimt", "keturiasdešimt", "penkiasdešimt",
        "šešiasdešimt", "septyniasdešimt", "aštuoniasdešimt", "devyniasdešimt",
    ];
    let hundreds = [
        "", "šimtas", "du šimtai", "trys šimtai", "keturi šimtai", "penki šimtai",
        "šeši šimtai", "septyni šimtai", "aštuoni šimtai", "devyni šimtai",
    ];

    let scales = [
        ("", "", ""),
        ("tūkstantis", "tūkstančiai", "tūkstančių"),
        ("milijonas", "milijonai", "milijonų"),
        ("milijardas", "milijardai", "milijardų"),
    ];

    let mut parts: Vec<String> = Vec::new();
    let mut num = n;
    let mut scale_idx = 0;

    while num > 0 && scale_idx < scales.len() {
        let chunk = (num % 1000) as usize;
        if chunk > 0 {
            let mut chunk_words = Vec::new();
            let h = chunk / 100;
            let rem = chunk % 100;
            let t = rem / 10;
            let o = rem % 10;

            if h > 0 {
                chunk_words.push(hundreds[h].to_string());
            }

            if (10..=19).contains(&rem) {
                chunk_words.push(teens[rem - 10].to_string());
            } else {
                if t > 0 {
                    chunk_words.push(tens[t].to_string());
                }
                if o > 0 {
                    chunk_words.push(ones[o].to_string());
                }
            }

            if scale_idx > 0 {
                let scale_word = if (11..=19).contains(&rem) {
                    scales[scale_idx].2
                } else if o == 1 {
                    scales[scale_idx].0
                } else if (2..=9).contains(&o) {
                    scales[scale_idx].1
                } else {
                    scales[scale_idx].2
                };
                chunk_words.push(scale_word.to_string());
            }

            parts.insert(0, chunk_words.join(" "));
        }
        num /= 1000;
        scale_idx += 1;
    }

    parts.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_line_calculations() {
        // 1 vnt. x 10.00 € (21% PVM)
        let calc = calculate_line(1_000_000, 1000, 2100);
        assert_eq!(calc.subtotal_cents, 1000);
        assert_eq!(calc.tax_cents, 210);
        assert_eq!(calc.total_cents, 1210);

        // 2.5 vnt. x 12.33 € (21% PVM)
        // 2.5 * 1233 = 3082.5 -> half-up -> 3083
        // 3083 * 0.21 = 647.43 -> half-up -> 647
        let calc2 = calculate_line(2_500_000, 1233, 2100);
        assert_eq!(calc2.subtotal_cents, 3083);
        assert_eq!(calc2.tax_cents, 647);
        assert_eq!(calc2.total_cents, 3730);

        // 0.333333 vnt. x 30.00 € (0% PVM)
        // 333333 * 3000 = 999999000 / 1000000 = 999.999 -> 1000
        let calc3 = calculate_line(333_333, 3000, 0);
        assert_eq!(calc3.subtotal_cents, 1000);
        assert_eq!(calc3.tax_cents, 0);
        assert_eq!(calc3.total_cents, 1000);
    }

    #[test]
    fn test_money_formatting_and_parsing() {
        assert_eq!(format_money_eur(10050), "100,50 €");
        assert_eq!(format_money_eur(123456789), "1 234 567,89 €");
        assert_eq!(format_money_eur(0), "0,00 €");
        assert_eq!(format_money_eur(-500), "-5,00 €");

        assert_eq!(parse_money_cents("100.50").unwrap(), 10050);
        assert_eq!(parse_money_cents("100,50").unwrap(), 10050);
        assert_eq!(parse_money_cents("1 234,56").unwrap(), 123456);
        assert_eq!(parse_money_cents("5").unwrap(), 500);
    }

    #[test]
    fn test_quantity_formatting_and_parsing() {
        assert_eq!(format_quantity(1_000_000), "1");
        assert_eq!(format_quantity(1_500_000), "1.5");
        assert_eq!(format_quantity(123_456), "0.123456");

        assert_eq!(parse_quantity_micros("1").unwrap(), 1_000_000);
        assert_eq!(parse_quantity_micros("1.5").unwrap(), 1_500_000);
        assert_eq!(parse_quantity_micros("0,123456").unwrap(), 123_456);
    }

    #[test]
    fn test_amount_in_words() {
        assert_eq!(amount_in_words_lt(0), "Nulis eurų 00 ct");
        assert_eq!(amount_in_words_lt(100), "Vienas euras 00 ct");
        assert_eq!(amount_in_words_lt(200), "Du eurai 00 ct");
        assert_eq!(amount_in_words_lt(1000), "Dešimt eurų 00 ct");
        assert_eq!(amount_in_words_lt(2100), "Dvidešimt vienas euras 00 ct");
        assert_eq!(amount_in_words_lt(12550), "Šimtas dvidešimt penki eurai 50 ct");
        assert_eq!(
            amount_in_words_lt(123456),
            "Vienas tūkstantis du šimtai trisdešimt keturi eurai 56 ct"
        );
    }
}
