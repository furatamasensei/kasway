<script setup lang="ts">
import { Head, Link } from "@inertiajs/vue3";
import LandingLayout from "@/layouts/LandingLayout.vue";

const products = [
  { title: "Checkout", href: "/products/checkout", description: "Single-use KPR-1 invoices with covenant escrow and instant settlement." },
  { title: "Payment Links", href: "/products/payment-links", description: "Reusable links that spawn fresh invoices for every buyer." },
  { title: "POS", href: "/products/pos", description: "Fast in-person Kaspa payments powered by rapid confirmations." },
  { title: "KPR-1 Wallet Protocol", href: "/products/kpr1-wallet", description: "Signed payment intents any compatible wallet can verify locally." },
];
</script>

<template>
  <Head>
    <title>Products</title>
    <meta name="description" content="Explore Kasway products: Checkout, Payment Links, POS, and KPR-1 Wallet Protocol." />
  </Head>
  <LandingLayout>
    <section class="mx-auto max-w-5xl px-4 py-20 sm:px-6">
      <p class="text-xs font-semibold uppercase tracking-wider text-primary">Products</p>
      <h1 class="mt-2 text-4xl font-bold tracking-tight">One covenant rail, every commerce surface</h1>
      <div class="mt-10 grid gap-6 sm:grid-cols-2">
        <Link
          v-for="p in products"
          :key="p.href"
          :href="p.href"
          class="rounded-xl border border-border bg-card p-6 transition hover:border-primary/40"
        >
          <h2 class="text-xl font-semibold">{{ p.title }}</h2>
          <p class="mt-2 text-sm text-muted-foreground">{{ p.description }}</p>
        </Link>
      </div>
    </section>
  </LandingLayout>
</template>
