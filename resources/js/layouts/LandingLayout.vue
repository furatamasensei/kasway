<script setup lang="ts">
import { Link } from "@inertiajs/vue3";

const navLinks = [
  { label: "Products", href: "/products" },
  { label: "Pricing", href: "/pricing" },
  { label: "Developers", href: "/developer" },
  { label: "Docs", href: "/en/getting-started/introduction" },
  { label: "Blog", href: "/blog" },
];

const footerColumns = [
  {
    title: "Products",
    links: [
      { label: "Overview", href: "/products" },
      { label: "Checkout", href: "/products/checkout" },
      { label: "Payment Links", href: "/products/payment-links" },
      { label: "POS", href: "/products/pos" },
      { label: "KPR-1 Wallet", href: "/products/kpr1-wallet" },
    ],
  },
  {
    title: "Developers",
    links: [
      { label: "Developer Hub", href: "/developer" },
      { label: "Documentation (EN)", href: "/en/getting-started/introduction" },
      { label: "Dokumentasi (ID)", href: "/id/getting-started/introduction" },
      { label: "API Reference", href: "/api-reference" },
    ],
  },
  {
    title: "Company",
    links: [
      { label: "Blog", href: "/blog" },
      { label: "Community", href: "/community" },
      { label: "Resources", href: "/resources" },
      { label: "Support", href: "/support" },
    ],
  },
  {
    title: "Legal",
    links: [
      { label: "Terms of Service", href: "/terms" },
      { label: "Privacy Policy", href: "/privacy" },
      { label: "Early Access", href: "/access" },
    ],
  },
];
</script>

<template>
  <div class="min-h-screen flex flex-col bg-background text-foreground">
    <header class="sticky top-0 z-40 border-b border-border/70 bg-background/85 backdrop-blur-md">
      <div class="mx-auto flex h-16 max-w-6xl items-center justify-between px-4 sm:px-6">
        <Link href="/" class="flex items-center gap-2.5 font-semibold tracking-tight">
          <img src="/kasway-logo-light.svg" alt="Kasway" class="h-7 w-auto hidden dark:block" />
          <img src="/kasway-logo-dark.svg" alt="Kasway" class="h-7 w-auto dark:hidden" />
          <span class="sr-only">Kasway</span>
        </Link>
        <nav class="hidden md:flex items-center gap-6 text-sm text-muted-foreground">
          <Link
            v-for="item in navLinks"
            :key="item.href"
            :href="item.href"
            class="transition-colors hover:text-foreground"
          >
            {{ item.label }}
          </Link>
        </nav>
        <div class="flex items-center gap-3">
          <a
            href="/api-reference"
            class="text-sm text-muted-foreground transition-colors hover:text-foreground hidden sm:inline"
          >
            API Reference
          </a>
          <Link
            href="/access"
            class="inline-flex h-9 items-center rounded-lg bg-primary px-4 text-sm font-medium text-primary-foreground transition hover:opacity-90"
          >
            Get Access
          </Link>
        </div>
      </div>
    </header>

    <main class="flex-1">
      <slot />
    </main>

    <footer class="border-t border-border bg-card/40">
      <div class="mx-auto max-w-6xl px-4 py-12 sm:px-6">
        <div class="grid gap-10 md:grid-cols-5">
          <div class="md:col-span-1">
            <Link href="/" class="inline-flex items-center gap-2 font-semibold">
              <img src="/kasway-logo-light.svg" alt="Kasway" class="h-6 w-auto hidden dark:block" />
              <img src="/kasway-logo-dark.svg" alt="Kasway" class="h-6 w-auto dark:hidden" />
            </Link>
            <p class="mt-3 text-xs leading-relaxed text-muted-foreground">
              Non-custodial commerce payments on Kaspa powered by KPR-1 intents and covenants.
            </p>
          </div>
          <div v-for="col in footerColumns" :key="col.title">
            <h3 class="text-xs font-semibold uppercase tracking-wider text-foreground">
              {{ col.title }}
            </h3>
            <ul class="mt-3 space-y-2 text-sm text-muted-foreground">
              <li v-for="link in col.links" :key="link.href">
                <a
                  v-if="link.href === '/api-reference'"
                  :href="link.href"
                  class="transition-colors hover:text-foreground"
                >
                  {{ link.label }}
                </a>
                <Link v-else :href="link.href" class="transition-colors hover:text-foreground">
                  {{ link.label }}
                </Link>
              </li>
            </ul>
          </div>
        </div>
        <div class="mt-10 flex flex-col gap-2 border-t border-border pt-6 text-xs text-muted-foreground sm:flex-row sm:items-center sm:justify-between">
          <p>© 2026 Kasway. Built on Kaspa covenants — zero custody.</p>
          <p>Sandbox API: <a href="https://api-sandbox.kasway.xyz/docs" class="underline hover:text-foreground">api-sandbox.kasway.xyz</a></p>
        </div>
      </div>
    </footer>
  </div>
</template>
