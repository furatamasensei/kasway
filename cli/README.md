# kasway-cli

CLI for Kasway merchants and AI coding agents. Manage stores, onboarding setup, invoices, payment links, subscriptions, API keys, webhooks, and regional pricing directly from the terminal.

## Install & Build

```bash
cd cli
npm install
npm run build
```

## Authentication

Browser login (default — opens `/sign-in` and captures the session via localhost loopback):

```bash
kasway login
kasway login --base-url http://127.0.0.1:8000
```

Email/password fallback:

```bash
kasway login --email merchant@example.com --password "your-password"
```

Headless / AI agent API key:

```bash
kasway login --api-key ksw_...
# or set KASWAY_API_KEY / KASWAY_TOKEN environment variable
```

## Examples

```bash
kasway whoami
kasway stores list
kasway stores create --name "Acme Shop"
kasway stores setup set --data '{"main_address":"kaspatest:..."}'
kasway stores regional set --policy fail_closed --countries US,ID,SG
kasway invoices create --name "Pro Plan" --amount 100000000
kasway api-keys create --name "Server" --scopes commerce:invoices:read,commerce:invoices:write
kasway webhooks create --url https://example.com/webhooks/kasway --events payment.confirmed,invoice.paid
kasway request GET /api/stores
```
