<script setup lang="ts">
import { Head } from "@inertiajs/vue3";
import LandingLayout from "@/layouts/LandingLayout.vue";
</script>

<template>
  <Head>
    <title>Checkout</title>
    <meta name="description" content="Non-custodial Kaspa checkout backed by signed KPR-1 payment intents." />
  </Head>
  <LandingLayout>
    <section class="mx-auto max-w-4xl px-4 py-20 sm:px-6">
      <p class="text-xs font-semibold uppercase tracking-wider text-primary">Product</p>
      <h1 class="mt-2 text-4xl font-bold tracking-tight">Kasway Checkout</h1>
      <p class="mt-4 text-lg text-muted-foreground">
        Every invoice becomes a signed, single-use KPR-1 intent. The customer's wallet verifies the terms locally, pays into the covenant, and settlement happens on-chain with zero custody.
      </p>
      <div class="mt-8 flex gap-4">
        <a href="https://docs.kasway.xyz/en/payments/kpr1-payment-flow" class="inline-flex h-10 items-center rounded-lg bg-primary px-5 text-sm font-medium text-primary-foreground">
          Read Payment Flow
        </a>
        <a href="/api-reference" class="inline-flex h-10 items-center rounded-lg border border-border px-5 text-sm font-medium hover:bg-accent">
          API Reference
        </a>
      </div>
    </section>
  </LandingLayout>
</template>
