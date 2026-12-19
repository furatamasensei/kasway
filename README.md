# Kasway

Commerce payments on Kaspa, built with [Laravel for Rust](https://laravel.com/rust/docs).

## Development

You need Rust and PostgreSQL.

```bash
cp .env.example .env
laravel key:generate
laravel migrate --seed
laravel dev
```

Set `KASPA_NODE_URL`, `KASWAY_PLATFORM_FEE_ADDRESS`, and `COVENANT_ARBITER_SECRET` in `.env` to take payments on tn10.

Run the tests with `cargo test`, and list the routes with `laravel route:list`.
