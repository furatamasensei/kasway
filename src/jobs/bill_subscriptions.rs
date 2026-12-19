use laravel::model::update;
use laravel::queue::{Queueable, job};

use crate::actions::subscriptions;
use crate::models::{CycleStatus, Subscription, SubscriptionCycle, SubscriptionStatus};

/// The most missed periods to bill one subscription in a run.
const MAX_PERIODS: usize = 100;

/// Invoice every subscription period that came due. One store's broken setup never stops the others.
#[derive(Queueable)]
pub struct BillSubscriptions;

#[job]
impl BillSubscriptions {
    async fn handle(self) -> laravel::Result<()> {
        // Periods whose invoice couldn't be minted stay pending. Pick them before billing adds more.
        let pending = SubscriptionCycle::query()
            .filter(SubscriptionCycle::status.eq(CycleStatus::Pending))
            .has_where(
                SubscriptionCycle::subscription,
                Subscription::status.eq(SubscriptionStatus::Active),
            )
            .order_by(SubscriptionCycle::updated_at)
            .limit(50)
            .get()
            .await?;

        for mut cycle in pending {
            if let Err(error) = subscriptions::invoice_cycle(cycle.id).await {
                laravel::report(error);
                update!(cycle {
                    updated_at: laravel::now()
                })
                .await?;
            }
        }

        let due = Subscription::query()
            .filter(Subscription::status.eq(SubscriptionStatus::Active))
            .filter(Subscription::next_billing_at.is_past())
            .order_by(Subscription::next_billing_at)
            .limit(50)
            .get()
            .await?;

        for subscription in due {
            for _ in 0..MAX_PERIODS {
                match subscriptions::bill_if_due(subscription.id).await {
                    Ok(true) => {}
                    Ok(false) => break,
                    Err(error) => {
                        laravel::report(error);
                        break;
                    }
                }
            }
        }

        Ok(())
    }
}
