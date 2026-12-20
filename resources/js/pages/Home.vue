<script setup lang="ts">
import { Head, Link } from "@inertiajs/vue3";
import {
  BlocksIcon,
  CodeIcon,
  LinkIcon,
  ShieldCheckIcon,
  WebhookIcon,
  ZapIcon,
} from "lucide-vue-next";
import LandingLayout from "@/layouts/LandingLayout.vue";

const features = [
  {
    icon: CodeIcon,
    title: "API-first",
    description:
      "Invoices, payment links, and subscriptions over a clean REST API — the same rail the dashboard runs on.",
  },
  {
    icon: WebhookIcon,
    title: "Signed webhooks",
    description:
      "Every payment outcome delivered as an HMAC-SHA256 signed event, with delivery inspection and safe replay built in.",
  },
  {
    icon: ShieldCheckIcon,
    title: "Scoped & signed",
    description:
      "Scoped API keys for every integration; every charge is a verified KPR-1 payment intent.",
  },
  {
    icon: ZapIcon,
    title: "Instant settlement",
    description:
      "Fast finality on Kaspa — funds settle straight into covenants with zero custody in between.",
  },
  {
    icon: LinkIcon,
    title: "Programmable money",
    description:
      "Issue payment links, checkouts, and recurring subscriptions from the dashboard or official SDKs.",
  },
  {
    icon: BlocksIcon,
    title: "Composable workflows",
    description:
      "Chain quote, charge, confirm, and reconcile into a single automated end-to-end flow.",
  },
];

const sdks = [
  { name: "TypeScript", install: "npm install kasway-sdk" },
  { name: "Rust", install: "cargo add kasway-sdk" },
  { name: "Go", install: "go get github.com/furatamasensei/kasway/sdk/go@v0.1.0" },
  { name: "Dart / Flutter", install: "dart pub add kasway_sdk" },
];
</script>

<template>
  <Head>
    <title>Payment Infrastructure for Programmable Money</title>
    <meta
      name="description"
      content="Accept non-custodial commerce payments on Kaspa with signed KPR-1 payment intents, covenant escrow, webhooks, and official SDKs."
    />
  </Head>

  <LandingLayout>
    <section class="relative overflow-hidden border-b border-border/60">
      <div class="mx-auto max-w-6xl px-4 py-20 sm:px-6 sm:py-28 text-center">
        <div class="inline-flex items-center gap-2 rounded-full border border-primary/30 bg-primary/10 px-3.5 py-1 text-xs font-medium text-primary">
          KPR-1 Payment Rail · Zero Custody
        </div>
        <h1 class="mx-auto mt-6 max-w-3xl text-4xl font-bold tracking-tight sm:text-6xl">
          Payment infrastructure for <span class="text-primary">programmable money</span>
        </h1>
        <p class="mx-auto mt-6 max-w-2xl text-lg text-muted-foreground">
          Turn merchant invoices into signed, single-use KPR-1 intents. Customers pay into a Kaspa covenant, and the covenant alone decides where the money goes.
        </p>
        <div class="mt-9 flex flex-wrap items-center justify-center gap-4">
          <Link
            href="/en/getting-started/introduction"
            class="inline-flex h-11 items-center rounded-lg bg-primary px-6 text-sm font-medium text-primary-foreground transition hover:opacity-90"
          >
            Read the Docs
          </Link>
          <a
            href="/api-reference"
            class="inline-flex h-11 items-center rounded-lg border border-border bg-card px-6 text-sm font-medium transition hover:bg-accent"
          >
            Explore API Reference
          </a>
        </div>
      </div>
    </section>

    <section class="mx-auto max-w-6xl px-4 py-20 sm:px-6">
      <div class="max-w-2xl">
        <p class="text-xs font-semibold uppercase tracking-wider text-primary">Built for builders</p>
        <h2 class="mt-2 text-3xl font-bold tracking-tight">Everything you need to settle on Kaspa</h2>
      </div>
      <div class="mt-10 grid gap-6 sm:grid-cols-2 lg:grid-cols-3">
        <article
          v-for="feature in features"
          :key="feature.title"
          class="rounded-xl border border-border bg-card p-6 transition hover:border-primary/40"
        >
          <component :is="feature.icon" class="h-5 w-5 text-primary" />
          <h3 class="mt-4 text-base font-semibold">{{ feature.title }}</h3>
          <p class="mt-2 text-sm leading-relaxed text-muted-foreground">{{ feature.description }}</p>
        </article>
      </div>
    </section>

    <section class="border-y border-border/60 bg-card/40">
      <div class="mx-auto max-w-6xl px-4 py-16 sm:px-6">
        <div class="max-w-2xl">
          <p class="text-xs font-semibold uppercase tracking-wider text-primary">Official SDKs</p>
          <h2 class="mt-2 text-2xl font-bold tracking-tight">Integrate in your language</h2>
        </div>
        <div class="mt-8 grid gap-4 sm:grid-cols-2">
          <div v-for="sdk in sdks" :key="sdk.name" class="rounded-lg border border-border bg-background p-4">
            <div class="text-xs font-semibold uppercase tracking-wider text-muted-foreground">{{ sdk.name }}</div>
            <code class="mt-2 block overflow-x-auto text-sm text-primary">{{ sdk.install }}</code>
          </div>
        </div>
      </div>
    </section>
  </LandingLayout>
</template>
