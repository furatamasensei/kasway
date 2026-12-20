use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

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
