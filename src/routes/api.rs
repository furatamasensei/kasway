use laravel::auth::Authenticate;
use laravel::http::middleware::{LimitUploads, Throttle};
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::guards::ApiTokens;
use crate::http::handlers::{
    admin, api_keys, arbitration, checkout, confirmation_policy, countries, currencies, default_store, docs, explorer,
    indexer_checkpoints, media, networks, oauth, oauth_clients, price, register, settlements, signing_keys, stores,
    tokens, user,
};
use crate::http::middleware::{ensure_admin, ensure_internal, ensure_owns_store, ensure_user_token};

pub fn routes(route: &mut Router) {
    route
        .middleware(Throttle::per_minute(120).bucket("public"))
        .group(public);
    route.middleware(Authenticate::via::<ApiTokens>()).group(merchant);

    route
        .prefix("/admin")
        .middleware(Authenticate::via::<ApiTokens>())
        .middleware(ensure_user_token)
        .middleware(ensure_admin)
        .group(admin);

    route.prefix("/internal").middleware(ensure_internal).group(|route| {
        route.get("/indexer-checkpoints", indexer_checkpoints::index);
        arbitrated_settlements(route);
    });
}

fn public(route: &mut Router) {
    route.get("/openapi.json", docs::spec);
    route.post("/register", register::store);
    route.post("/login", tokens::store);
    route.post("/oauth/token", oauth::token);

    route.get("/networks", networks::index);
    route.get("/networks/{network}", networks::show);
    route.get("/price", price::show);
    route.get("/signing-keys", signing_keys::index);

    route.prefix("/checkout").group(|route| {
        route.prefix("/invoices/{invoice}").group(|route| {
            route.get("/", checkout::invoices::show);
            route.get("/intent", checkout::invoices::intent);
            route.post("/finalization", checkout::invoices::finalize);
            route.post("/payments", checkout::invoices::pay);
            route.post("/release-drafts", checkout::escrow::draft_release);
            route.post("/releases", checkout::escrow::release);
            route.post("/refund-drafts", checkout::escrow::draft_refund);
            route.post("/refunds", checkout::escrow::refund);
            route.post("/settlement-drafts", checkout::escrow::draft_settlement);
            route.post("/settlements", checkout::escrow::settle);
        });

        route.get("/links/{payment_link}", checkout::links::show);
        route.post("/links/{payment_link}/invoices", checkout::links::store);

        route.get("/subscriptions/{subscription}", checkout::subscriptions::show);
        route.get("/subscriptions/{subscription}/intent", checkout::subscriptions::intent);
        route.delete("/subscriptions/{subscription}", checkout::subscriptions::destroy);
    });

    route.prefix("/explorer").group(|route| {
        route.get("/intents/{payment_intent}", explorer::intent);
        route.get("/intents/{payment_intent}/settlement-proof", explorer::intent_proof);
        route.get("/invoices/{invoice}", explorer::invoice);
        route.get("/invoices/{invoice}/settlement-proof", explorer::invoice_proof);
        route.get("/payment-requests/{canonical_hash}", explorer::payment_request);
        route.get("/transactions/{tx_id}", explorer::transaction);
    });

    route.prefix("/arbitration").group(|route| {
        route.get("/evaluators", arbitration::evaluators::index);
        route.post("/evaluators", arbitration::evaluators::store);
        route.get("/evaluators/{evaluator_profile}", arbitration::evaluators::show);

        route.post("/quotes", arbitration::engagements::quote);
        route.post("/engagements", arbitration::engagements::store);
        route.get("/engagements/{evaluator_engagement}", arbitration::engagements::show);
        route.post(
            "/engagements/{evaluator_engagement}/dispute-drafts",
            arbitration::engagements::draft_dispute,
        );
        route.post(
            "/engagements/{evaluator_engagement}/disputes",
            arbitration::engagements::dispute,
        );

        route.post("/cases", arbitration::cases::store);

        route.prefix("/cases/{dispute_case}").group(|route| {
            route.get("/", arbitration::cases::show);
            route.get("/messages", arbitration::messages::index);
            route.post("/messages", arbitration::messages::store);
            route.post("/decision-commitments", arbitration::decisions::commit);
            route.post("/decisions", arbitration::decisions::reveal);
            route.post("/settlement-drafts", arbitration::settlements::draft_decision);
            route.post("/settlements", arbitration::settlements::decide);
            route.post("/mutual-settlement-drafts", arbitration::settlements::draft_split);
            route.post("/mutual-settlements", arbitration::settlements::split);
            route.post("/feedback", arbitration::cases::feedback);
        });
    });
}

fn merchant(route: &mut Router) {
    route.post("/logout", tokens::destroy);
    route.get("/user", user::show);
    route.get("/confirmation-policy", confirmation_policy::show);
    route.get("/currencies", currencies::index);
    route.get("/countries", countries::index);

    route
        .post("/media", media::store)
        .middleware(LimitUploads::megabytes(110));
    route.delete("/media/{media}", media::destroy);

    route.middleware(ensure_user_token).group(|route| {
        route.put("/confirmation-policy", confirmation_policy::update);
        route.put("/default-store", default_store::update);

        resource!(api_keys);
        route.post("/api-keys/{api_key}/rotation", api_keys::rotation::store);

        resource!(oauth_clients);
        route.post("/oauth/authorize", oauth::authorize);

        resource!(stores::{store});
    });

    resource!(stores::{index});

    route.scope_bindings().middleware(ensure_owns_store).group(|route| {
        resource!(stores::{show, update});
        route.get("/stores/{store}/overview", stores::overview::show);
        route.get("/stores/{store}/setup", stores::setup::show);
        route.put("/stores/{store}/setup", stores::setup::update);
        route.post("/stores/{store}/setup/import", stores::setup::import::store);
        route.get("/stores/{store}/regional-pricing", stores::regional_pricing::show);
        route.put("/stores/{store}/regional-pricing", stores::regional_pricing::update);

        resource!(stores::invoices);
        resource!(stores::payment_links);
        resource!(stores::subscription_plans);
        resource!(stores::subscription_customers);
        resource!(stores::subscriptions);
        resource!(stores::subscriptions::invoices);

        resource!(stores::webhook_endpoints);
        route.post(
            "/stores/{store}/webhook-endpoints/{webhook_endpoint}/secret",
            stores::webhook_endpoints::secret::store,
        );
        resource!(stores::webhook_endpoints::test_events);
        resource!(stores::webhook_events);
        resource!(stores::webhook_events::replays);
        resource!(stores::webhook_deliveries);
        resource!(stores::webhook_deliveries::replays);
    });
}

fn admin(route: &mut Router) {
    route.get("/overview", admin::overview::show);
    route.get("/merchants", admin::merchants::index);
    route.get("/merchants/{user}", admin::merchants::show);
    route.get("/stores", admin::stores::index);
    route.get("/stores/{store}", admin::stores::show);
    route.get("/invoices", admin::invoices::index);
    route.get("/invoices/{invoice}", admin::invoices::show);
    route.get("/disputes", admin::disputes::index);
    route.get("/disputes/{dispute_case}", admin::disputes::show);

    arbitrated_settlements(route);
}

/// Settlements the arbiter panel signed. Holding these routes isn't enough to move funds.
fn arbitrated_settlements(route: &mut Router) {
    route.prefix("/invoices/{invoice}").group(|route| {
        route.post("/release-drafts", settlements::draft_release);
        route.post("/releases", settlements::release);
        route.post("/refund-drafts", settlements::draft_refund);
        route.post("/refunds", settlements::refund);
    });
}
