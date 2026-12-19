use laravel::config::Config;
use laravel::schedule::{self, Schedule};

use crate::config::kasway::Covenant;
use crate::jobs::{BillSubscriptions, CapturePayments, ExpireInvoices, ObservePayments};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule, config: &Config) {
    let covenant = config.section::<Covenant>();

    if covenant.node_url.is_some() {
        schedule
            .job(ObservePayments)
            .every_five_seconds()
            .without_overlapping()
            .on_one_runner();

        if covenant.keeper_secret.is_some() {
            schedule
                .job(CapturePayments)
                .every_ten_seconds()
                .without_overlapping()
                .on_one_runner();
        }
    }

    schedule
        .job(ExpireInvoices)
        .every_ten_seconds()
        .without_overlapping()
        .on_one_runner();
    schedule
        .job(BillSubscriptions)
        .every_thirty_seconds()
        .without_overlapping()
        .on_one_runner();
}
