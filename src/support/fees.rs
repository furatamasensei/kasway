use std::collections::HashSet;

use serde_json::{Value, json};

use crate::config::kasway::Payments;
use crate::models::StoreSetup;
use crate::support::{canonical, is_kaspa_address};

const MAX_BPS: i64 = 10_000;
const MAX_SPLITS: usize = 5;
const SOMPI_PER_KAS: f64 = 100_000_000.0;

/// KIP-9 charges about this much storage mass, divided by its value, for each output.
const STORAGE_MASS_PARAM: i64 = 1_000_000_000_000;

/// Consensus caps a transaction at 500,000. The margin covers the keeper's change output.
const MAX_STORAGE_MASS: i64 = 450_000;

/// Smallest `kasway_fee` output allowed (0.025 KAS, storage mass 400,000 < 450,000).
/// Smaller computed fees are waived so low-value invoices (down to 0.2 KAS) can still settle on-chain.
const MIN_FEE_OUTPUT_SOMPI: i64 = 2_500_000;

/// The rates a store charges, checked and ready to divide any payment.
pub struct Rates {
    merchant_address: String,
    tax: Option<Share>,
    splits: Vec<Share>,
    platform: Share,
    platform_flat: i64,
    minimum: i64,
}

struct Share {
    identifier: String,
    address: String,
    bps: i64,
}

impl Share {
    fn of(&self, amount: i64) -> i64 {
        bps_of(amount, self.bps)
    }
}

impl Rates {
    pub fn resolve(setup: Option<&StoreSetup>, payments: &Payments) -> laravel::Result<Self> {
        let merchant_address = setup
            .and_then(|setup| setup.main_address.as_deref())
            .filter(|a| is_kaspa_address(a));

        let (Some(setup), Some(merchant_address)) = (setup, merchant_address) else {
            laravel::abort!(422, "Set the store's own Kaspa payout address before taking payments.");
        };

        if !is_kaspa_address(&payments.platform_fee_address) {
            laravel::abort!(422, "The platform fee address must be a Kaspa address.");
        }

        Ok(Self {
            merchant_address: merchant_address.to_owned(),
            tax: tax(setup)?,
            splits: splits(setup)?,
            platform: Share {
                identifier: "platform".to_owned(),
                address: payments.platform_fee_address.clone(),
                bps: payments.platform_fee_bps,
            },
            platform_flat: payments.platform_fee_flat_sompi,
            minimum: payments.minimum_sompi,
        })
    }

    /// A hash of the rates alone. A merchant who publishes it lets customers check
    /// that nobody swapped the payout addresses before signing the intent.
    pub fn commitment(&self) -> String {
        let mut splits: Vec<&Share> = self.splits.iter().collect();
        splits.sort_by(|a, b| a.identifier.cmp(&b.identifier));

        canonical::hash(&json!({
            "version": 1,
            "merchantAddress": self.merchant_address,
            "tax": {
                "enabled": self.tax.is_some(),
                "bps": self.tax.as_ref().map_or(0, |tax| tax.bps),
                "address": self.tax.as_ref().map(|tax| &tax.address),
            },
            "splits": splits
                .iter()
                .map(|split| json!({ "identifier": split.identifier, "address": split.address, "bps": split.bps }))
                .collect::<Vec<_>>(),
            "platformFee": {
                "bps": self.platform.bps,
                "flatSompi": self.platform_flat,
                "address": self.platform.address,
            },
        }))
    }

    /// Divide a payment into the ordered outputs the covenant pays.
    pub fn outputs(&self, amount: i64) -> laravel::Result<Vec<Value>> {
        if amount < self.minimum {
            laravel::abort!(
                422,
                "An invoice must be at least {} KAS (got {} KAS), or its payouts are too small to settle on-chain.",
                self.minimum as f64 / SOMPI_PER_KAS,
                amount as f64 / SOMPI_PER_KAS
            );
        }

        let raw_platform_fee = self.platform.of(amount) + self.platform_flat;
        let platform_fee = if raw_platform_fee < MIN_FEE_OUTPUT_SOMPI {
            0
        } else {
            raw_platform_fee
        };
        let tax = self.tax.as_ref().map(|tax| (tax, tax.of(amount)));
        let splits: Vec<_> = self.splits.iter().map(|split| (split, split.of(amount))).collect();
        let shares = tax.iter().chain(&splits).map(|(_, amount)| *amount);

        if shares.clone().any(|share| share <= 0) {
            laravel::abort!(422, "The tax and every split must come to at least 1 sompi.");
        }

        let merchant_net = amount - platform_fee - shares.clone().sum::<i64>();

        if merchant_net <= 0 {
            laravel::abort!(422, "The tax, splits, and platform fee leave nothing for the merchant.");
        }

        let mass: i64 = [merchant_net, platform_fee]
            .into_iter()
            .chain(shares)
            .filter(|value| *value > 0)
            .map(|value| STORAGE_MASS_PARAM / value)
            .sum();

        if mass > MAX_STORAGE_MASS {
            laravel::abort!(
                422,
                "This payment can't settle on-chain because a payout is too small. Raise the amount or remove small tax and split shares."
            );
        }

        let mut outputs = vec![output("merchant_net", &self.merchant_address, merchant_net)];

        if let Some((tax, amount)) = tax {
            outputs.push(output("tax", &tax.address, amount));
        }

        for (split, amount) in splits {
            let mut value = output("split", &split.address, amount);
            value["identifier"] = json!(split.identifier);
            value["percentage"] = percentage(split.bps);
            outputs.push(value);
        }

        if platform_fee > 0 {
            outputs.push(output("kasway_fee", &self.platform.address, platform_fee));
        }

        Ok(outputs)
    }
}

/// The smallest total that still leaves `subtotal` after the platform takes its fee.
pub fn total_with_fee(subtotal: i64, payments: &Payments) -> laravel::Result<i64> {
    let bps = i128::from(payments.platform_fee_bps);
    let target = i128::from(subtotal) + i128::from(payments.platform_fee_flat_sompi);
    let whole = i128::from(MAX_BPS);

    if bps >= whole {
        laravel::abort!(422, "Customers can't cover a platform fee of 100% or more.");
    }

    let fee = |total: i128| total * bps / whole;
    let mut total = (target * whole + whole - bps - 1) / (whole - bps);

    while total > target && (total - 1) - fee(total - 1) >= target {
        total -= 1;
    }

    let total = i64::try_from(total).map_err(|_| laravel::abort(422))?;
    if total - subtotal < MIN_FEE_OUTPUT_SOMPI {
        return Ok(subtotal);
    }

    Ok(total)
}

/// A percentage with at most two decimals, in hundredths of a percent.
pub fn percentage_to_bps(percentage: f64) -> Option<i64> {
    let bps = (percentage * 100.0).round();
    let exact = percentage.is_finite() && (bps / 100.0 - percentage).abs() <= 1e-7;

    exact.then_some(bps as i64)
}

fn tax(setup: &StoreSetup) -> laravel::Result<Option<Share>> {
    if !setup.tax_enabled {
        return Ok(None);
    }

    let Some(address) = setup.tax_address.clone().filter(|address| is_kaspa_address(address)) else {
        laravel::abort!(422, "Collecting tax needs a Kaspa address to send it to.");
    };

    let Some(bps) = setup.tax_percentage.and_then(percentage_to_bps).filter(|bps| *bps > 0) else {
        laravel::abort!(422, "The tax percentage must be above 0 with at most two decimals.");
    };

    Ok(Some(Share {
        identifier: "tax".to_owned(),
        address,
        bps,
    }))
}

fn splits(setup: &StoreSetup) -> laravel::Result<Vec<Share>> {
    if !setup.split_enabled {
        return Ok(Vec::new());
    }

    if !(1..=MAX_SPLITS).contains(&setup.splits.len()) {
        laravel::abort!(422, "Split payments need between 1 and {MAX_SPLITS} addresses.");
    }

    let mut identifiers = HashSet::new();
    let mut addresses = HashSet::new();
    let mut shares = Vec::new();

    for split in setup.splits.iter() {
        if split.identifier.is_empty() || !identifiers.insert(&split.identifier) {
            laravel::abort!(422, "Every split needs its own identifier.");
        }

        if !is_kaspa_address(&split.address) || !addresses.insert(&split.address) {
            laravel::abort!(422, "Every split needs its own Kaspa address.");
        }

        let Some(bps) = percentage_to_bps(split.percentage).filter(|bps| *bps > 0) else {
            laravel::abort!(422, "Every split percentage must be above 0 with at most two decimals.");
        };

        shares.push(Share {
            identifier: split.identifier.clone(),
            address: split.address.clone(),
            bps,
        });
    }

    if shares.iter().map(|share| share.bps).sum::<i64>() > MAX_BPS {
        laravel::abort!(422, "Split percentages can't add up to more than 100%.");
    }

    Ok(shares)
}

fn bps_of(amount: i64, bps: i64) -> i64 {
    (i128::from(amount) * i128::from(bps) / i128::from(MAX_BPS)) as i64
}

fn output(role: &str, address: &str, amount: i64) -> Value {
    json!({ "role": role, "address": address, "amountSompi": amount.to_string() })
}

/// The number JavaScript's `JSON.stringify` prints, since wallets hash these bytes: `10`, never `10.0`.
fn percentage(bps: i64) -> Value {
    if bps % 100 == 0 {
        json!(bps / 100)
    } else {
        json!(bps as f64 / 100.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rates(splits: &[(&str, i64)], tax_bps: i64) -> Rates {
        let share = |identifier: &str, bps| Share {
            identifier: identifier.to_owned(),
            address: format!("kaspatest:{identifier}00000001"),
            bps,
        };

        Rates {
            merchant_address: "kaspatest:merchant0001".to_owned(),
            tax: (tax_bps > 0).then(|| share("tax", tax_bps)),
            splits: splits.iter().map(|(identifier, bps)| share(identifier, *bps)).collect(),
            platform: share("platform", 200),
            platform_flat: 0,
            minimum: 200_000_000,
        }
    }

    #[test]
    fn the_smallest_invoice_still_fits_an_eleven_percent_tax() {
        let outputs = rates(&[], 1_100).outputs(200_000_000).unwrap();
        let amounts: Vec<_> = outputs
            .iter()
            .map(|output| output["amountSompi"].as_str().unwrap())
            .collect();

        assert_eq!(amounts, ["174000000", "22000000", "4000000"]);
        assert!(rates(&[], 0).outputs(199_999_999).is_err());
    }

    #[test]
    fn refuses_payouts_too_small_to_settle() {
        assert!(rates(&[("dust", 1)], 0).outputs(200_000_000).is_err());
    }

    #[test]
    fn the_commitment_ignores_split_order_but_not_rates() {
        let commitment = rates(&[("a", 250), ("b", 500)], 0).commitment();

        assert_eq!(commitment, rates(&[("b", 500), ("a", 250)], 0).commitment());
        assert_ne!(commitment, rates(&[("a", 251), ("b", 500)], 0).commitment());
    }

    #[test]
    fn waives_tiny_platform_fee_so_point_two_kas_settles_on_chain() {
        let mut low = rates(&[], 0);
        low.minimum = 20_000_000;

        let outputs = low.outputs(20_000_000).unwrap();
        assert_eq!(outputs.len(), 1);
        assert_eq!(outputs[0]["role"], "merchant_net");
        assert_eq!(outputs[0]["amountSompi"], "20000000");
        assert!(low.outputs(19_999_999).is_err());

        let with_fee = low.outputs(125_000_000).unwrap();
        assert_eq!(with_fee.len(), 2);
        assert_eq!(with_fee[1]["role"], "kasway_fee");
        assert_eq!(with_fee[1]["amountSompi"], "2500000");
    }

    #[test]
    fn customer_pays_waives_fee_below_minimum_output() {
        let payments = Payments {
            network: "tn10".to_owned(),
            platform_fee_bps: 200,
            platform_fee_flat_sompi: 0,
            platform_fee_address: "kaspatest:platform0001".to_owned(),
            minimum_sompi: 20_000_000,
            signing_seed: None,
            signing_key_id: "k1".to_owned(),
        };
        assert_eq!(total_with_fee(20_000_000, &payments).unwrap(), 20_000_000);
        assert!(total_with_fee(200_000_000, &payments).unwrap() > 200_000_000);
    }

    #[test]
    fn percentages_print_like_javascript() {
        let printed: Vec<_> = [1_000, 250, 1].map(|bps| percentage(bps).to_string()).into();

        assert_eq!(printed, ["10", "2.5", "0.01"]);
        assert_eq!(percentage_to_bps(2.555), None);
    }
}
