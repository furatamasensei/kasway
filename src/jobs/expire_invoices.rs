use laravel::queue::{Queueable, job};

use crate::actions::invoices;
use crate::models::{IntentStatus, Invoice, InvoiceStatus, PaymentIntent};

/// Expire invoices nobody paid in time.
#[derive(Queueable)]
pub struct ExpireInvoices;

#[job]
impl ExpireInvoices {
    async fn handle(self) -> laravel::Result<()> {
        // A submitted transaction keeps its invoice open, so leave those out or they fill the batch.
        let unpaid = PaymentIntent::tx_id.is_null() | PaymentIntent::status.eq(IntentStatus::Failed);

        let due = Invoice::query()
            .filter(Invoice::status.eq(InvoiceStatus::Open))
            .filter(Invoice::expires_at.is_past())
            .has_where(Invoice::payment_intent, unpaid)
            .order_by(Invoice::expires_at)
            .limit(100)
            .get()
            .await?;

        for invoice in due {
            if let Err(error) = invoices::expire_if_due(invoice.id).await {
                laravel::report(error);
            }
        }

        Ok(())
    }
}
