use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::oauth;
use crate::models::OAuthClient;
use crate::services::content;

pub async fn home() -> Page {
    inertia::render("Home", ())
}

pub async fn pricing() -> Page {
    inertia::render("Pricing", ())
}

pub async fn developer() -> Page {
    inertia::render("Developer", ())
}

pub async fn community() -> Page {
    inertia::render("Community", ())
}

pub async fn resources() -> Page {
    inertia::render("Resources", ())
}

pub async fn support() -> Page {
    inertia::render("Support", ())
}

pub async fn terms() -> Page {
    inertia::render("Terms", ())
}

pub async fn privacy() -> Page {
    inertia::render("Privacy", ())
}

pub async fn access() -> Page {
    inertia::render("Access", ())
}

pub async fn maintenance() -> Page {
    inertia::render("Maintenance", ())
}

pub async fn sign_in() -> Page {
    inertia::render("Auth/SignIn", ())
}

pub async fn register() -> Page {
    inertia::render("Auth/Register", ())
}

#[laravel::query]
pub struct OAuthAuthorizeQuery {
    pub client_id: Option<String>,
    pub redirect_uri: Option<String>,
    pub code_challenge: Option<String>,
    pub code_challenge_method: Option<String>,
    pub scope: Option<String>,
    pub state: Option<String>,
    pub webhook_url: Option<String>,
}

pub async fn oauth_authorize(Query(query): Query<OAuthAuthorizeQuery>) -> laravel::Result<Page> {
    let client_id = query.client_id.unwrap_or_default();
    let redirect_uri = query.redirect_uri.unwrap_or_default();
    let code_challenge = query.code_challenge.unwrap_or_default();
    let code_challenge_method = query.code_challenge_method.unwrap_or_default();
    let scope = query.scope.unwrap_or_default();
    let state = query.state.unwrap_or_default();
    let webhook_url = query.webhook_url.unwrap_or_default();

    let (client_prop, error) = if client_id.is_empty() || redirect_uri.is_empty() {
        (None, Some("Missing client_id or redirect_uri.".to_owned()))
    } else if code_challenge_method != "S256" || code_challenge.len() < 43 {
        (None, Some("PKCE S256 code_challenge is required.".to_owned()))
    } else {
        match OAuthClient::query()
            .filter(OAuthClient::client_id.eq(&client_id))
            .first()
            .await?
            .filter(OAuthClient::is_active)
        {
            None => (None, Some("Unknown or revoked OAuth client.".to_owned())),
            Some(client) if !client.allows_redirect_uri(&redirect_uri) => (
                None,
                Some("Redirect URI does not match any registered URI for this client.".to_owned()),
            ),
            Some(client) => match oauth::parse_scopes(Some(&scope)) {
                Err(err) => (None, Some(err)),
                Ok(_) => (
                    Some(json!({
                        "client_id": client.client_id,
                        "name": client.name,
                        "redirect_uri": redirect_uri,
                    })),
                    None,
                ),
            },
        }
    };

    let scopes = oauth::parse_scopes(Some(&scope)).unwrap_or_default();
    let scope_list: Vec<String> = scopes
        .iter()
        .filter_map(|s| serde_json::to_value(s).ok())
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();

    Ok(inertia::render(
        "Auth/OAuthAuthorize",
        props! {
            client => client_prop,
            error => error,
            scopes => scope_list,
            params => json!({
                "client_id": client_id,
                "redirect_uri": redirect_uri,
                "code_challenge": code_challenge,
                "code_challenge_method": code_challenge_method,
                "scope": scope,
                "state": state,
                "webhook_url": webhook_url,
            }),
        },
    ))
}

pub async fn dashboard_index() -> Page {
    inertia::render("Dashboard/Index", ())
}

pub async fn dashboard_stores() -> Page {
    inertia::render("Dashboard/Stores", ())
}

pub async fn dashboard_store_setup() -> Page {
    inertia::render("Dashboard/StoreSetup", ())
}

pub async fn dashboard_invoices() -> Page {
    inertia::render("Dashboard/Invoices", ())
}

pub async fn dashboard_payment_links() -> Page {
    inertia::render("Dashboard/PaymentLinks", ())
}

pub async fn dashboard_subscriptions() -> Page {
    inertia::render("Dashboard/Subscriptions", ())
}

pub async fn dashboard_api_keys() -> Page {
    inertia::render("Dashboard/ApiKeys", ())
}

pub async fn dashboard_webhooks() -> Page {
    inertia::render("Dashboard/Webhooks", ())
}

pub async fn dashboard_regional_pricing() -> Page {
    inertia::render("Dashboard/RegionalPricing", ())
}

pub async fn dashboard_settings() -> Page {
    inertia::render("Dashboard/Settings", ())
}

pub async fn products_index() -> Page {
    inertia::render("Products/Index", ())
}

pub async fn products_checkout() -> Page {
    inertia::render("Products/Checkout", ())
}

pub async fn products_payment_links() -> Page {
    inertia::render("Products/PaymentLinks", ())
}

pub async fn products_pos() -> Page {
    inertia::render("Products/Pos", ())
}

pub async fn products_kpr1_wallet() -> Page {
    inertia::render("Products/Kpr1Wallet", ())
}

pub async fn blog_index() -> Page {
    let posts = content::list_blog_posts();
    inertia::render("Blog/Index", props! { posts })
}

pub async fn blog_show(Params(slug): Params<String>) -> laravel::Result<Page> {
    let Some(post) = content::load_blog_post(&slug) else {
        laravel::abort!(404);
    };
    Ok(inertia::render("Blog/Show", props! { post }))
}

pub async fn docs_redirect() -> Redirect {
    Redirect::to("/en/getting-started/introduction")
}

pub async fn docs_en_root() -> laravel::Result<Page> {
    render_doc("en", "getting-started/introduction")
}

pub async fn docs_id_root() -> laravel::Result<Page> {
    render_doc("id", "getting-started/introduction")
}

pub async fn docs_en(Params(slug): Params<String>) -> laravel::Result<Page> {
    render_doc("en", &slug)
}

pub async fn docs_id(Params(slug): Params<String>) -> laravel::Result<Page> {
    render_doc("id", &slug)
}

fn render_doc(locale: &str, slug: &str) -> laravel::Result<Page> {
    let Some(doc) = content::load_doc(locale, slug) else {
        laravel::abort!(404);
    };
    Ok(inertia::render("Docs/Show", props! { doc }).with_view_data("lang", locale))
}
