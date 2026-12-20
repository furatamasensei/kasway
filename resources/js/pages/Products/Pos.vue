<script setup lang="ts">
import { Head } from "@inertiajs/vue3";
import LandingLayout from "@/layouts/LandingLayout.vue";
</script>

<template>
  <Head>
    <title>POS</title>
    <meta name="description" content="Fast in-person Kaspa point-of-sale payments with configurable confirmations." />
  </Head>
  <LandingLayout>
    <section class="mx-auto max-w-4xl px-4 py-20 sm:px-6">
      <p class="text-xs font-semibold uppercase tracking-wider text-primary">Product</p>
      <h1 class="mt-2 text-4xl font-bold tracking-tight">Kasway POS</h1>
      <p class="mt-4 text-lg text-muted-foreground">
        Accept in-person KAS payments with rapid Kaspa confirmations, customizable confirmation policies, and automatic webhook notifications for your terminal.
      </p>
      <div class="mt-8">
        <a href="https://docs.kasway.xyz/en/payments/pos-integration" class="inline-flex h-10 items-center rounded-lg bg-primary px-5 text-sm font-medium text-primary-foreground">
          POS Integration Guide
        </a>
      </div>
    </section>
  </LandingLayout>
</template>
