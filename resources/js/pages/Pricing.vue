<script setup lang="ts">
import { Head, Link } from "@inertiajs/vue3";
import LandingLayout from "@/layouts/LandingLayout.vue";

const plans = [
  {
    name: "Developer Sandbox",
    price: "$0",
    period: "tn10 testnet",
    description: "Build and test full KPR-1 checkout, webhooks, and covenant settlement flows.",
    features: [
      "Unlimited testnet invoices",
      "Full REST API & OpenAPI 3.1 spec",
      "Signed webhooks & replay inspector",
      "Official TS, Rust, Go & Dart SDKs",
    ],
    cta: "Start Building",
    href: "/en/getting-started/introduction",
  },
  {
    name: "Mainnet Commerce",
    price: "2%",
    period: "platform fee per settled invoice",
    description: "Transparent covenant-enforced settlement fee with zero monthly subscription.",
    features: [
      "Non-custodial covenant escrow",
      "Payment links & recurring subscriptions",
      "Regional pricing & tax splits",
      "Decentralized arbitration panel support",
    ],
    cta: "Request Access",
    href: "/access",
    featured: true,
  },
];
</script>

<template>
  <Head>
    <title>Pricing</title>
    <meta name="description" content="Simple, transparent pricing for Kasway commerce payments on Kaspa." />
  </Head>
  <LandingLayout>
    <section class="mx-auto max-w-5xl px-4 py-20 sm:px-6">
      <div class="text-center">
        <p class="text-xs font-semibold uppercase tracking-wider text-primary">Pricing</p>
        <h1 class="mt-2 text-4xl font-bold tracking-tight">Simple, covenant-enforced pricing</h1>
        <p class="mx-auto mt-4 max-w-xl text-muted-foreground">
          No custody, no monthly lock-in. Pay a flat percentage only when an invoice settles on-chain.
        </p>
      </div>
      <div class="mt-14 grid gap-6 md:grid-cols-2">
        <div
          v-for="plan in plans"
          :key="plan.name"
          class="rounded-2xl border p-8"
          :class="plan.featured ? 'border-primary bg-card' : 'border-border bg-card/50'"
        >
          <h2 class="text-xl font-semibold">{{ plan.name }}</h2>
          <div class="mt-4 flex items-baseline gap-2">
            <span class="text-4xl font-bold">{{ plan.price }}</span>
            <span class="text-sm text-muted-foreground">{{ plan.period }}</span>
          </div>
          <p class="mt-3 text-sm text-muted-foreground">{{ plan.description }}</p>
          <ul class="mt-6 space-y-2.5 text-sm">
            <li v-for="f in plan.features" :key="f" class="flex items-center gap-2">
              <span class="text-primary">✓</span>
              <span>{{ f }}</span>
            </li>
          </ul>
          <Link
            :href="plan.href"
            class="mt-8 inline-flex h-10 w-full items-center justify-center rounded-lg text-sm font-medium transition"
            :class="plan.featured ? 'bg-primary text-primary-foreground hover:opacity-90' : 'border border-border hover:bg-accent'"
          >
            {{ plan.cta }}
          </Link>
        </div>
      </div>
    </section>
  </LandingLayout>
</template>
