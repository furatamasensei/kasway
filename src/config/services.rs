use laravel::config::Section;

#[derive(Clone, Section)]
pub struct Turnstile {
    #[env("TURNSTILE_SECRET")]
    pub secret: Option<String>,
}

#[derive(Clone, Section)]
pub struct Prices {
    #[env("PRICE_API_URL", default = "https://api.coingecko.com/api/v3/simple/price")]
    pub url: String,
}
