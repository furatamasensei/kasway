# Kasway

The Kasway API: commerce payments on Kaspa. A merchant's invoice becomes a signed, single-use KPR-1 intent. The
customer's wallet verifies it, pays into a covenant, and the covenant alone decides where the money goes.

Keep these true in every change:

- **No custody.** The app never receives or stores a customer's or merchant's private key.
- **Fail closed.** A payment that doesn't match its intent never marks an invoice paid.
- **Covenant-only settlement.** No database change moves escrowed funds.
- **Consent is signed.** Everything the payer agrees to is inside the signed intent.

## Project Layout

- `src/app.rs` — Application configuration, error rendering, and schedules.
- `src/routes/` — `api.rs` (the API) and `web.rs` (social login).
- `src/http/` — Handlers by resource, middleware, and the API token guard.
- `src/actions/` — What the app does: intents, settlements, billing, arbitration, and webhooks.
- `src/jobs/` — Observing payments, capturing, expiring, billing, and webhook delivery.
- `src/services/` — The Kaspa node and the covenants, which Laravel has nothing for.
- `src/models/` — Models with their factories and policies.
- `crates/kasway-covenant/` — The only code that builds covenant scripts and transactions.
- `tests/feature/` — Feature tests. They use a fake Kaspa node, but compile and sign real covenants.

Upgrading `silverscript-lang` or a `kaspa-*` crate changes the address of every new covenant. Finalized intents keep
their own scripts.

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
