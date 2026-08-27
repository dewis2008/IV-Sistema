use crate::domain::contracts::{AgingReportSummary, Invoice};
use chrono::NaiveDate;

pub fn calculate_aging_buckets(
    invoices: &[Invoice],
    current_date: NaiveDate,
) -> AgingReportSummary {
    let mut current_cents = 0;
    let mut overdue_30_cents = 0;
    let mut overdue_60_cents = 0;
    let mut overdue_90_plus_cents = 0;

    for inv in invoices {
        if inv.status != "issued" || inv.kind == "credit_note" {
            continue;
        }

        let outstanding = inv.total_cents - inv.paid_cents - inv.credited_cents;
        if outstanding <= 0 {
            continue;
        }

        if let Ok(due_date) = NaiveDate::parse_from_str(&inv.due_date, "%Y-%m-%d") {
            if due_date >= current_date {
                current_cents += outstanding;
            } else {
                let days_overdue = (current_date - due_date).num_days();
                if days_overdue <= 30 {
                    overdue_30_cents += outstanding;
                } else if days_overdue <= 60 {
                    overdue_60_cents += outstanding;
                } else {
                    overdue_90_plus_cents += outstanding;
                }
            }
        } else {
            current_cents += outstanding;
        }
    }

    let total_outstanding_cents =
        current_cents + overdue_30_cents + overdue_60_cents + overdue_90_plus_cents;

    AgingReportSummary {
        current_cents,
        overdue_30_cents,
        overdue_60_cents,
        overdue_90_plus_cents,
        total_outstanding_cents,
    }
}
