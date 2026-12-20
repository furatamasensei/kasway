// Specific "what it does" and "when to use it" doc copy for every endpoint in resources/openapi.json.
// Keys match `${METHOD.toUpperCase()} ${path}`.

export const ENDPOINT_DOCS = {
  // Public
  "GET /openapi.json": {
    does: "fetch the live OpenAPI 3.1.0 specification served by this Kasway instance",
    when: "you want to inspect supported routes, schemas, or feed the spec into API tooling or documentation viewers",
  },
  "GET /networks": {
    does: "retrieve all Kaspa networks enabled on this Kasway instance along with their metadata",
    when: "you want to populate a network selector or verify whether mainnet/tn10 is available before creating invoices",
  },
  "GET /networks/{network}": {
    does: "fetch configuration details for a single Kaspa network by identifier (for example `tn10` or `mainnet`)",
    when: "you want to check network-specific parameters or validate a network ID configured in your app",
  },
  "GET /price": {
    does: "retrieve the current KAS spot price cached by Kasway (refreshed every minute)",
    when: "you want to show an estimated KAS amount for a fiat price in your storefront or checkout UI",
  },
  "GET /signing-keys": {
    does: "download the public Ed25519 keys Kasway uses to sign KPR-1 payment intents",
    when: "a wallet or verifier needs to independently validate the signature on a payment intent before paying",
  },

  // Auth
  "POST /register": {
    does: "create a new merchant account protected by a Cloudflare Turnstile token",
    when: "onboarding a new merchant through your sign-up form",
  },
  "POST /login": {
    does: "authenticate a merchant or admin with email, password, and a Turnstile token to obtain a bearer token (`kwt_*`)",
    when: "signing a user into the dashboard or CLI before calling authenticated merchant endpoints",
  },
  "POST /logout": {
    does: "revoke the bearer token currently attached to the client",
    when: "a user signs out or you want to immediately invalidate an active session token",
  },

  // OAuth
  "GET /oauth-clients": {
    does: "list all OAuth 2.0 partner clients registered by the authenticated merchant",
    when: "rendering a developer apps dashboard or checking existing client IDs and redirect URIs",
  },
  "POST /oauth-clients": {
    does: "register a new self-service OAuth 2.0 partner client with exact allowed redirect URIs",
    when: "onboarding a multi-tenant SaaS POS or third-party integration to Connect with Kasway",
  },
  "GET /oauth-clients/{oauth_client}": {
    does: "fetch metadata and allowed redirect URIs for a single owned OAuth client by its `client_id` (`kwo_*`)",
    when: "inspecting or verifying configuration for a specific OAuth integration",
  },
  "PUT /oauth-clients/{oauth_client}": {
    does: "update the display name or exact allowed redirect URIs of an owned OAuth client",
    when: "rotating callback URLs or renaming a registered partner integration",
  },
  "DELETE /oauth-clients/{oauth_client}": {
    does: "revoke an owned OAuth client so it can no longer authorize new codes or exchange tokens",
    when: "decommissioning a partner integration or responding to a compromised client",
  },
  "POST /oauth/authorize": {
    does: "record merchant consent for a store and issue a short-lived, single-use authorization code (`kwc_*`) bound to a PKCE `S256` challenge",
    when: "the authenticated merchant clicks Approve on the Connect with Kasway consent screen",
  },
  "POST /oauth/token": {
    does: "exchange a single-use authorization code and PKCE `code_verifier` for a store-scoped bearer token (`kwt_*`), `store_id`, and optional one-time `webhook_secret` without Turnstile",
    when: "completing the OAuth 2.0 callback on a POS or partner server to start calling store-scoped Kasway endpoints",
  },

  // Checkout
  "GET /checkout/invoices/{invoice}": {
    does: "fetch the public, customer-facing summary of an invoice (status, amounts, expiry, and payment state)",
    when: "rendering a checkout page or polling whether a customer's invoice has been paid",
  },
  "GET /checkout/invoices/{invoice}/intent": {
    does: "retrieve the signed, single-use KPR-1 payment intent terms for an invoice",
    when: "a customer wallet needs the canonical payment terms to verify and pay into the escrow covenant",
  },
  "POST /checkout/invoices/{invoice}/finalization": {
    does: "lock an invoice with the customer's refund address so its covenant script and payment address are finalized",
    when: "the customer wallet is ready to pay and needs the final covenant destination",
  },
  "POST /checkout/invoices/{invoice}/payments": {
    does: "report a broadcasted Kaspa payment transaction ID to Kasway so the chain observer tracks it",
    when: "immediately after the customer's wallet broadcasts the payment transaction",
  },
  "POST /checkout/invoices/{invoice}/release-drafts": {
    does: "build an unsigned covenant transaction draft that releases escrowed funds to the merchant",
    when: "a customer confirms delivery and their wallet needs the draft payload to sign",
  },
  "POST /checkout/invoices/{invoice}/releases": {
    does: "submit the customer's signature to broadcast a finalized escrow release transaction",
    when: "after the customer wallet signs the draft returned by `release-drafts`",
  },
  "POST /checkout/invoices/{invoice}/refund-drafts": {
    does: "build an unsigned covenant transaction draft that refunds escrowed funds back to the customer",
    when: "a merchant agrees to issue a refund and needs the draft payload to sign",
  },
  "POST /checkout/invoices/{invoice}/refunds": {
    does: "submit the merchant and fee signatures to broadcast a finalized escrow refund transaction",
    when: "after signing the draft returned by `refund-drafts`",
  },
  "POST /checkout/invoices/{invoice}/settlement-drafts": {
    does: "build an unsigned mutual settlement draft splitting escrowed funds between merchant and customer",
    when: "both parties agree on a partial split and need the draft transaction to sign",
  },
  "POST /checkout/invoices/{invoice}/settlements": {
    does: "submit customer, merchant, and fee signatures to broadcast a mutual split settlement",
    when: "after both parties sign the draft returned by `settlement-drafts`",
  },
  "GET /checkout/links/{payment_link}": {
    does: "fetch public details for a reusable payment link (title, amount, currency, and availability)",
    when: "displaying a hosted checkout page for a shareable payment link",
  },
  "POST /checkout/links/{payment_link}/invoices": {
    does: "generate a fresh single-use invoice from an active payment link",
    when: "a customer clicks pay on a reusable payment link and needs their own invoice to settle",
  },
  "GET /checkout/subscriptions/{subscription}": {
    does: "fetch customer-facing details for a recurring subscription",
    when: "showing a subscriber their current plan, billing status, and next period in a wallet or portal",
  },
  "DELETE /checkout/subscriptions/{subscription}": {
    does: "cancel a subscription so no future recurring invoices are generated",
    when: "a customer chooses to stop their recurring payments",
  },
  "GET /checkout/subscriptions/{subscription}/intent": {
    does: "retrieve the signed KPR-1 payment intent for the subscription's latest open invoice",
    when: "a customer wallet is paying the current billing cycle of a subscription",
  },

  // Explorer
  "GET /explorer/intents/{payment_intent}": {
    does: "inspect the stored terms and metadata of a payment intent",
    when: "auditing or debugging what a wallet agreed to for a specific payment intent",
  },
  "GET /explorer/intents/{payment_intent}/settlement-proof": {
    does: "fetch the cryptographic settlement proof tying a payment intent to its on-chain covenant transaction",
    when: "independently verifying that an intent settled on Kaspa without trusting the dashboard",
  },
  "GET /explorer/invoices/{invoice}": {
    does: "look up the public payment status and timeline of an invoice",
    when: "verifying an invoice state from an external explorer or support tool without merchant credentials",
  },
  "GET /explorer/invoices/{invoice}/settlement-proof": {
    does: "fetch the on-chain settlement proof for a specific invoice",
    when: "providing auditable proof of payment or settlement to a buyer, merchant, or auditor",
  },
  "GET /explorer/payment-requests/{canonical_hash}": {
    does: "look up a KPR-1 payment request using its canonical SHA-256 hash",
    when: "you have a hashed intent reference from a wallet receipt and need to fetch the full request record",
  },
  "GET /explorer/transactions/{tx_id}": {
    does: "inspect Kaspa transaction details as observed by Kasway",
    when: "debugging payment confirmations or linking a receipt to its on-chain transaction ID",
  },

  // Arbitration
  "GET /arbitration/evaluators": {
    does: "list independent evaluators who currently publish valid dispute-resolution offers",
    when: "choosing an evaluator before opening an engagement or showing a marketplace directory",
  },
  "POST /arbitration/evaluators": {
    does: "register a new evaluator profile using a BIP-340 signed raw JSON payload",
    when: "an independent arbiter wants to advertise availability and fee terms on the evaluator marketplace",
  },
  "GET /arbitration/evaluators/{evaluator_profile}": {
    does: "fetch public profile details, keys, and offer terms for a single evaluator",
    when: "reviewing an evaluator's terms before requesting a quote",
  },
  "POST /arbitration/quotes": {
    does: "request a signed dispute-resolution fee quote from an evaluator",
    when: "estimating arbitration cost before committing to an engagement",
  },
  "POST /arbitration/engagements": {
    does: "create an evaluator engagement signed by customer, seller, and evaluator",
    when: "locking in an agreed evaluator to guard an escrowed payment against future disputes",
  },
  "GET /arbitration/engagements/{evaluator_engagement}": {
    does: "retrieve the terms, participants, and status of an evaluator engagement",
    when: "checking engagement details before opening a dispute or verifying signatures",
  },
  "POST /arbitration/engagements/{evaluator_engagement}/dispute-drafts": {
    does: "build an unsigned transaction draft that moves escrowed funds into the dispute covenant",
    when: "a customer or seller initiates a dispute and needs the covenant transaction draft to sign",
  },
  "POST /arbitration/engagements/{evaluator_engagement}/disputes": {
    does: "submit signed transaction inputs to move escrowed funds into the dispute covenant",
    when: "after signing the draft returned by `dispute-drafts`",
  },
  "POST /arbitration/cases": {
    does: "open a formal dispute case linked to an engagement using a signed payload",
    when: "escrowed funds are in the dispute covenant and parties need a case workspace for evidence and rulings",
  },
  "GET /arbitration/cases/{dispute_case}": {
    does: "fetch the current state, parties, commitment, and outcome of a dispute case",
    when: "polling dispute progress or rendering a case detail view",
  },
  "GET /arbitration/cases/{dispute_case}/messages": {
    does: "list encrypted messages exchanged inside a dispute case",
    when: "displaying the case evidence thread for authorized participants to decrypt locally",
  },
  "POST /arbitration/cases/{dispute_case}/messages": {
    does: "post a signed, end-to-end encrypted message into a dispute case thread",
    when: "a customer, seller, or evaluator submits evidence or responds during a dispute",
  },
  "POST /arbitration/cases/{dispute_case}/decision-commitments": {
    does: "commit the hash of an evaluator's ruling before revealing it (commit-reveal scheme)",
    when: "an evaluator locks in their decision without exposing it prematurely",
  },
  "POST /arbitration/cases/{dispute_case}/decisions": {
    does: "reveal the evaluator's signed ruling matching an earlier commitment",
    when: "the commitment phase completes and the evaluator publishes the final decision",
  },
  "POST /arbitration/cases/{dispute_case}/settlement-drafts": {
    does: "build an unsigned settlement draft executing the evaluator's revealed decision",
    when: "preparing the on-chain payout after a ruling has been revealed",
  },
  "POST /arbitration/cases/{dispute_case}/settlements": {
    does: "submit the evaluator and fee signatures to finalize a decision-based settlement",
    when: "after signing the draft returned by `settlement-drafts`",
  },
  "POST /arbitration/cases/{dispute_case}/mutual-settlement-drafts": {
    does: "build an unsigned split settlement draft agreed upon directly by both disputing parties",
    when: "customer and seller resolve a dispute mutually without waiting for an evaluator ruling",
  },
  "POST /arbitration/cases/{dispute_case}/mutual-settlements": {
    does: "submit all required signatures to broadcast a mutual dispute settlement",
    when: "after signing the draft returned by `mutual-settlement-drafts`",
  },
  "POST /arbitration/cases/{dispute_case}/feedback": {
    does: "submit a signed rating and review for the evaluator after a case settles",
    when: "a dispute is closed and a participant wants to record evaluator reputation",
  },

  // Account
  "GET /user": {
    does: "fetch the profile and store summary of the currently authenticated merchant",
    when: "loading the active user's account details after login or checking token validity",
  },
  "GET /confirmation-policy": {
    does: "retrieve the merchant's default Kaspa confirmation threshold and any per-amount overrides",
    when: "you want to inspect or display how many confirmations are required before invoices are marked paid",
  },
  "PUT /confirmation-policy": {
    does: "update the merchant's default confirmation count and amount-based override rules",
    when: "you want to tighten or relax confirmation requirements for low- or high-value invoices",
  },
  "PUT /default-store": {
    does: "change which store is selected by default for the authenticated merchant account",
    when: "switching the merchant's primary workspace after creating or selecting another store",
  },
  "GET /currencies": {
    does: "list all fiat and crypto currencies supported for invoicing and pricing",
    when: "populating a currency dropdown when creating stores, invoices, or subscription plans",
  },
  "GET /countries": {
    does: "list supported country codes for merchant setup and regional pricing",
    when: "populating country selectors in tax, store setup, or regional pricing forms",
  },
  "POST /media": {
    does: "upload an image or media asset (up to 110 MB) to attach to store branding or checkout pages",
    when: "saving a merchant logo, banner, or product image before linking it to a store or payment link",
  },
  "DELETE /media/{media}": {
    does: "permanently remove a previously uploaded media asset owned by the merchant",
    when: "cleaning up unused logos or replacing outdated checkout assets",
  },

  // API Keys
  "GET /api-keys": {
    does: "list API keys belonging to the authenticated merchant (without exposing raw secrets)",
    when: "rendering an API key management page or auditing active integrations",
  },
  "POST /api-keys": {
    does: "create a new scoped API key and return its raw secret once",
    when: "provisioning server-to-server credentials for a backend, plugin, or CI integration",
  },
  "GET /api-keys/{api_key}": {
    does: "fetch metadata and scopes for a single API key",
    when: "inspecting when a key was created, last used, or what permissions it holds",
  },
  "DELETE /api-keys/{api_key}": {
    does: "immediately revoke an API key so future requests using it are rejected",
    when: "decommissioning an integration or responding to a leaked key",
  },
  "POST /api-keys/{api_key}/rotation": {
    does: "rotate an existing API key secret and return the new secret once",
    when: "performing routine credential rotation or replacing a suspected compromised secret",
  },

  // Stores
  "GET /stores": {
    does: "list all stores owned by the authenticated merchant",
    when: "rendering a store switcher or resolving the `store` ID needed for invoice and webhook calls",
  },
  "POST /stores": {
    does: "create a new merchant store workspace",
    when: "onboarding a new brand, website, or business unit under the same merchant account",
  },
  "GET /stores/{store}": {
    does: "fetch full settings and metadata for a single store",
    when: "opening a store's settings screen or verifying its current status",
  },
  "PUT /stores/{store}": {
    does: "replace editable fields on a store record",
    when: "saving a full store settings form where every field is submitted",
  },
  "PATCH /stores/{store}": {
    does: "update only the provided fields on a store record",
    when: "toggling a single store setting (such as name or status) without resending the whole object",
  },
  "GET /stores/{store}/overview": {
    does: "fetch aggregated dashboard metrics (volume, invoice counts, and recent activity) for a store",
    when: "displaying the store home dashboard or summary cards",
  },
  "GET /stores/{store}/setup": {
    does: "retrieve a store's payout address, tax, split, redirect, webhook setup, and configuration commitment",
    when: "checking whether a store is ready to accept live payments or populating the setup wizard",
  },
  "PUT /stores/{store}/setup": {
    does: "update payout destination, tax rules, fee/revenue splits, redirect URLs, and webhook defaults for a store",
    when: "configuring or updating how payments for a store are routed and settled",
  },
  "POST /stores/{store}/setup/import": {
    does: "copy selected setup sections from another store owned by the same merchant",
    when: "spinning up a new store quickly using an existing store's payout, tax, or webhook configuration",
  },
  "GET /stores/{store}/regional-pricing": {
    does: "fetch the store's regional pricing adjustments by country",
    when: "reviewing localized checkout pricing rules for international customers",
  },
  "PUT /stores/{store}/regional-pricing": {
    does: "replace the store's regional pricing policy rules",
    when: "saving updated country-specific discounts or price multipliers",
  },

  // Invoices
  "GET /stores/{store}/invoices": {
    does: "list invoices created for a store with optional pagination and search filters",
    when: "displaying order history, reconciling payments, or searching for a customer's invoice",
  },
  "POST /stores/{store}/invoices": {
    does: "create a new single-use invoice that can be turned into a signed KPR-1 payment intent",
    when: "starting a checkout flow for an order, cart, or manual bill",
  },
  "GET /stores/{store}/invoices/{invoice}": {
    does: "fetch an invoice along with its payment summary and current lifecycle state",
    when: "checking whether a specific order is open, paid, expired, refunded, or cancelled",
  },
  "DELETE /stores/{store}/invoices/{invoice}": {
    does: "cancel an invoice that has not been paid yet",
    when: "a customer abandons checkout or an order is voided before payment arrives",
  },

  // Payment Links
  "GET /stores/{store}/payment-links": {
    does: "list reusable payment links belonging to a store",
    when: "managing shareable checkout links inside the merchant dashboard",
  },
  "POST /stores/{store}/payment-links": {
    does: "create a reusable payment link that spawns fresh invoices each time a customer pays",
    when: "selling fixed-price products, donations, or sending one link to multiple buyers",
  },
  "GET /stores/{store}/payment-links/{payment_link}": {
    does: "fetch configuration and status details for a single payment link",
    when: "opening a payment link editor or displaying its shareable checkout details",
  },
  "PUT /stores/{store}/payment-links/{payment_link}": {
    does: "update a payment link's enabled/disabled status",
    when: "pausing or re-activating a shareable payment link with a full update payload",
  },
  "PATCH /stores/{store}/payment-links/{payment_link}": {
    does: "partially update a payment link's enabled/disabled status",
    when: "quickly toggling whether a payment link accepts new checkouts",
  },

  // Subscriptions
  "GET /stores/{store}/subscription-plans": {
    does: "list recurring billing plans configured for a store",
    when: "displaying available tiers or choosing a plan before creating a subscription",
  },
  "POST /stores/{store}/subscription-plans": {
    does: "create a new recurring subscription plan with price, currency, and billing interval",
    when: "launching a new membership or SaaS pricing tier",
  },
  "GET /stores/{store}/subscription-plans/{subscription_plan}": {
    does: "fetch details for a single subscription plan",
    when: "viewing or editing an existing plan's pricing and billing cadence",
  },
  "PUT /stores/{store}/subscription-plans/{subscription_plan}": {
    does: "replace editable fields on a subscription plan",
    when: "saving a full plan edit form",
  },
  "PATCH /stores/{store}/subscription-plans/{subscription_plan}": {
    does: "update only the provided fields on a subscription plan",
    when: "tweaking a single plan attribute without resending every field",
  },
  "DELETE /stores/{store}/subscription-plans/{subscription_plan}": {
    does: "archive a subscription plan so new subscriptions cannot be started on it",
    when: "retiring an old pricing tier while preserving historical records",
  },
  "GET /stores/{store}/subscription-customers": {
    does: "list customers registered for recurring billing in a store",
    when: "looking up a subscriber profile before creating or managing their subscriptions",
  },
  "POST /stores/{store}/subscription-customers": {
    does: "register a new customer record for recurring subscriptions",
    when: "enrolling a buyer before attaching them to a subscription plan",
  },
  "GET /stores/{store}/subscription-customers/{subscription_customer}": {
    does: "fetch details for a single subscription customer",
    when: "viewing contact info or history for a specific subscriber",
  },
  "PUT /stores/{store}/subscription-customers/{subscription_customer}": {
    does: "replace editable fields on a subscription customer record",
    when: "saving a full customer profile update",
  },
  "PATCH /stores/{store}/subscription-customers/{subscription_customer}": {
    does: "update only the provided fields on a subscription customer record",
    when: "changing a customer's email or metadata without sending the full record",
  },
  "GET /stores/{store}/subscriptions": {
    does: "list recurring subscriptions for a store",
    when: "monitoring active, paused, or cancelled subscribers in the merchant dashboard",
  },
  "POST /stores/{store}/subscriptions": {
    does: "enroll a customer into a subscription plan and start recurring billing",
    when: "a buyer signs up for a recurring membership or service",
  },
  "GET /stores/{store}/subscriptions/{subscription}": {
    does: "fetch a subscription along with its customer details and the 20 latest billing periods",
    when: "inspecting billing cycle status, overdue periods, or renewal history",
  },
  "PUT /stores/{store}/subscriptions/{subscription}": {
    does: "change a subscription's lifecycle status (pause, resume, or cancel)",
    when: "updating subscription status via a full PUT request",
  },
  "PATCH /stores/{store}/subscriptions/{subscription}": {
    does: "change a subscription's lifecycle status (pause, resume, or cancel)",
    when: "pausing, resuming, or cancelling a customer's recurring billing",
  },
  "GET /stores/{store}/subscriptions/{subscription}/invoices": {
    does: "list all invoices generated across a subscription's billing periods",
    when: "showing a subscriber's billing history or auditing unpaid cycles",
  },
  "POST /stores/{store}/subscriptions/{subscription}/invoices": {
    does: "issue a fresh invoice to re-bill the subscription's latest expired period",
    when: "retrying collection after a previous billing cycle expired unpaid",
  },

  // Webhooks
  "GET /stores/{store}/webhook-endpoints": {
    does: "list webhook endpoints registered for a store",
    when: "auditing which URLs receive payment and dispute event notifications",
  },
  "POST /stores/{store}/webhook-endpoints": {
    does: "register a new webhook URL and return its HMAC signing secret once",
    when: "connecting your backend server to receive real-time Kasway event notifications",
  },
  "GET /stores/{store}/webhook-endpoints/{webhook_endpoint}": {
    does: "fetch configuration and subscribed event types for a single webhook endpoint",
    when: "inspecting or editing a specific webhook destination",
  },
  "PUT /stores/{store}/webhook-endpoints/{webhook_endpoint}": {
    does: "replace editable settings on a webhook endpoint",
    when: "saving a full webhook configuration form",
  },
  "PATCH /stores/{store}/webhook-endpoints/{webhook_endpoint}": {
    does: "update only the provided fields on a webhook endpoint",
    when: "enabling, disabling, or changing subscribed events without resending every field",
  },
  "DELETE /stores/{store}/webhook-endpoints/{webhook_endpoint}": {
    does: "delete a webhook endpoint and stop delivering future events to it",
    when: "retiring an old callback URL or cleaning up test endpoints",
  },
  "POST /stores/{store}/webhook-endpoints/{webhook_endpoint}/secret": {
    does: "rotate a webhook endpoint's HMAC-SHA256 signing secret and return the new secret once",
    when: "rotating webhook credentials or recovering from a leaked signing secret",
  },
  "POST /stores/{store}/webhook-endpoints/{webhook_endpoint}/test-events": {
    does: "dispatch a synthetic test webhook event signed with the endpoint's secret",
    when: "verifying that your receiver endpoint is reachable and validates `X-Kasway-Signature` correctly",
  },
  "GET /stores/{store}/webhook-events": {
    does: "list domain events emitted for a store",
    when: "debugging missing notifications or reviewing past invoice/settlement events",
  },
  "GET /stores/{store}/webhook-events/{webhook_event}": {
    does: "fetch the full payload and metadata for a single webhook event",
    when: "inspecting exactly what event data was generated before replaying it",
  },
  "POST /stores/{store}/webhook-events/{webhook_event}/replays": {
    does: "re-queue an existing webhook event for delivery to all subscribed endpoints",
    when: "recovering after a receiver outage by re-sending a missed event",
  },
  "GET /stores/{store}/webhook-deliveries": {
    does: "list webhook delivery attempts including HTTP status codes and retry state",
    when: "troubleshooting failed or slow webhook deliveries to your server",
  },
  "GET /stores/{store}/webhook-deliveries/{webhook_delivery}": {
    does: "fetch details and response excerpt for a single webhook delivery attempt",
    when: "diagnosing why a specific webhook POST failed or timed out",
  },
  "POST /stores/{store}/webhook-deliveries/{webhook_delivery}/replays": {
    does: "retry a single webhook delivery attempt against its target endpoint",
    when: "re-delivering one failed notification after fixing your receiver",
  },

  // Admin
  "GET /admin/overview": {
    does: "fetch platform-wide operator metrics (merchants, stores, invoices, and disputes)",
    when: "rendering the internal admin overview dashboard",
  },
  "GET /admin/merchants": {
    does: "list merchant accounts across the entire platform",
    when: "searching or reviewing registered merchants as a platform operator",
  },
  "GET /admin/merchants/{user}": {
    does: "fetch account details for a specific merchant",
    when: "investigating a support ticket or auditing a merchant's activity",
  },
  "GET /admin/stores": {
    does: "list stores belonging to all merchants on the platform",
    when: "monitoring store onboarding, status, or volume across Kasway",
  },
  "GET /admin/stores/{store}": {
    does: "fetch a store record together with its owner and volume metrics",
    when: "reviewing a specific store during compliance checks or support investigations",
  },
  "GET /admin/invoices": {
    does: "list invoices across all stores and merchants",
    when: "searching for any platform invoice as an operator",
  },
  "GET /admin/invoices/{invoice}": {
    does: "fetch detailed invoice state across any merchant store",
    when: "investigating a payment issue or preparing an arbitrated settlement",
  },
  "GET /admin/disputes": {
    does: "list all dispute cases across the platform",
    when: "monitoring open or stalled disputes as an admin operator",
  },
  "GET /admin/disputes/{dispute_case}": {
    does: "fetch full details for any dispute case on the platform",
    when: "reviewing case state and evidence history for operator oversight",
  },
  "POST /admin/invoices/{invoice}/release-drafts": {
    does: "build an unsigned arbitrated release transaction draft for a disputed invoice",
    when: "an arbiter panel rules in favor of the merchant and needs the draft payload to sign",
  },
  "POST /admin/invoices/{invoice}/releases": {
    does: "submit arbiter panel signatures to broadcast an arbitrated escrow release",
    when: "after enough arbiters sign the draft returned by `release-drafts`",
  },
  "POST /admin/invoices/{invoice}/refund-drafts": {
    does: "build an unsigned arbitrated refund transaction draft for a disputed invoice",
    when: "an arbiter panel rules in favor of the customer and needs the draft payload to sign",
  },
  "POST /admin/invoices/{invoice}/refunds": {
    does: "submit arbiter panel and fee signatures to broadcast an arbitrated escrow refund",
    when: "after enough arbiters sign the draft returned by `refund-drafts`",
  },

  // Internal
  "GET /internal/indexer-checkpoints": {
    does: "fetch the chain observer's latest block/DAA checkpoints",
    when: "monitoring indexer lag or verifying observer health from internal infrastructure",
  },
  "POST /internal/invoices/{invoice}/release-drafts": {
    does: "build an unsigned arbitrated release draft via the internal token-protected endpoint",
    when: "an automated arbiter coordinator service prepares a release transaction without an admin session",
  },
  "POST /internal/invoices/{invoice}/releases": {
    does: "submit arbiter panel signatures to broadcast an arbitrated release via the internal API",
    when: "an automated arbiter coordinator finishes collecting signatures for a merchant payout",
  },
  "POST /internal/invoices/{invoice}/refund-drafts": {
    does: "build an unsigned arbitrated refund draft via the internal token-protected endpoint",
    when: "an automated arbiter coordinator service prepares a refund transaction without an admin session",
  },
  "POST /internal/invoices/{invoice}/refunds": {
    does: "submit arbiter panel and fee signatures to broadcast an arbitrated refund via the internal API",
    when: "an automated arbiter coordinator finishes collecting signatures for a customer refund",
  },
};
