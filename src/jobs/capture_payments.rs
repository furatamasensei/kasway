use laravel::container::Inject;
use laravel::model::update;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};

use crate::actions::settlements;
use crate::models::{CovenantState, Invoice, InvoiceStatus, PaymentIntent};
use crate::services::kaspa_node::KaspaNode;

/// Pay merchants whose capture window passed without a dispute.
#[derive(Queueable)]
pub struct CapturePayments;

#[job]
impl CapturePayments {
    async fn handle(self, node: Inject<dyn KaspaNode>) -> laravel::Result<()> {
        free_abandoned_holds().await?;

        // The chain checks lock times against its own clock, which trails ours.
        let now = node.clock().await?.past_median_time;
        let ready = PaymentIntent::covenant_state.eq(CovenantState::Funded) & PaymentIntent::capture_time.lt(now);

        let invoices = Invoice::query()
            .filter(Invoice::status.eq(InvoiceStatus::Open))
            .has_where(Invoice::payment_intent, ready)
            .order_by(Invoice::updated_at)
            .limit(10)
            .get()
            .await?;

        for mut invoice in invoices {
            if let Err(error) = settlements::capture(&invoice).await {
                laravel::report(error);
                // Go to the back of the line, so one stuck escrow doesn't hold up the rest.
                update!(invoice {
                    updated_at: laravel::now()
                })
                .await?;
            }
        }

        Ok(())
    }
}

/// A process that stops while broadcasting leaves its escrow held. Freeing it is safe: if the
/// broadcast did go through, the escrow is empty and the chain refuses a second spend.
async fn free_abandoned_holds() -> laravel::Result<()> {
    let holds = [
        (CovenantState::Settling, CovenantState::Funded),
        (CovenantState::Releasing, CovenantState::Funded),
        (CovenantState::Refunding, CovenantState::Funded),
        (CovenantState::SettlingMutual, CovenantState::Funded),
        (CovenantState::OpeningDispute, CovenantState::Funded),
        (CovenantState::DisputeSettling, CovenantState::DisputeOpen),
    ];

    for (held, ready) in holds {
        let abandoned = PaymentIntent::query()
            .filter(PaymentIntent::covenant_state.eq(held))
            .filter(PaymentIntent::updated_at.lt(laravel::now().minus(10.minutes())));

        update!(abandoned { covenant_state: ready }).await?;
    }

    Ok(())
}
