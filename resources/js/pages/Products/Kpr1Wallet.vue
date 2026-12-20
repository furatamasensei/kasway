<script setup lang="ts">
import { Head } from "@inertiajs/vue3";
import LandingLayout from "@/layouts/LandingLayout.vue";
</script>

<template>
  <Head>
    <title>KPR-1 Wallet Protocol</title>
    <meta name="description" content="Open payment request specification for verifiable, non-custodial Kaspa commerce." />
  </Head>
  <LandingLayout>
    <section class="mx-auto max-w-4xl px-4 py-20 sm:px-6">
      <p class="text-xs font-semibold uppercase tracking-wider text-primary">Protocol</p>
      <h1 class="mt-2 text-4xl font-bold tracking-tight">KPR-1 Wallet Protocol</h1>
      <p class="mt-4 text-lg text-muted-foreground">
        Signed payment requests give wallets cryptographic proof of amount, destination, expiry, and fee splits before the user approves a single transaction.
      </p>
      <div class="mt-8 flex gap-4">
        <a href="https://docs.kasway.xyz/en/payments/what-is-kpr1" class="inline-flex h-10 items-center rounded-lg bg-primary px-5 text-sm font-medium text-primary-foreground">
          What is KPR-1?
        </a>
        <a href="https://docs.kasway.xyz/en/payments/wallet-conformance" class="inline-flex h-10 items-center rounded-lg border border-border px-5 text-sm font-medium hover:bg-accent">
          Wallet Conformance
        </a>
      </div>
    </section>
  </LandingLayout>
</template>
