<script setup lang="ts">
import { Head } from "@inertiajs/vue3";
import LandingLayout from "@/layouts/LandingLayout.vue";
</script>

<template>
  <Head>
    <title>Payment Links</title>
    <meta name="description" content="Shareable payment links that create fresh Kaspa invoices on demand." />
  </Head>
  <LandingLayout>
    <section class="mx-auto max-w-4xl px-4 py-20 sm:px-6">
      <p class="text-xs font-semibold uppercase tracking-wider text-primary">Product</p>
      <h1 class="mt-2 text-4xl font-bold tracking-tight">Payment Links</h1>
      <p class="mt-4 text-lg text-muted-foreground">
        Create reusable links for fixed-price items, digital goods, or donations. Each buyer receives a fresh, single-use invoice with its own signed KPR-1 intent.
      </p>
      <div class="mt-8">
        <a href="https://docs.kasway.xyz/en/reference/commerce" class="inline-flex h-10 items-center rounded-lg bg-primary px-5 text-sm font-medium text-primary-foreground">
          View Reference
        </a>
      </div>
    </section>
  </LandingLayout>
</template>
