<script setup lang="ts">
import { Head } from "@inertiajs/vue3";
import LandingLayout from "@/layouts/LandingLayout.vue";
</script>

<template>
  <Head>
    <title>Terms of Service</title>
    <meta name="description" content="Kasway terms of service for non-custodial Kaspa payment infrastructure." />
  </Head>
  <LandingLayout>
    <article class="prose prose-neutral dark:prose-invert mx-auto max-w-3xl px-4 py-20 sm:px-6">
      <h1>Terms of Service</h1>
      <p>Kasway provides non-custodial software infrastructure that turns merchant invoices into signed KPR-1 payment intents settled directly through Kaspa covenants.</p>
      <h2>Non-Custodial Operation</h2>
      <p>Kasway never receives, holds, or stores customer or merchant private keys. Settlement rules are enforced strictly by the covenant scripts agreed to in the signed payment intent.</p>
      <h2>Sandbox Usage</h2>
      <p>The sandbox environment operates on the Kaspa tn10 testnet for integration testing and carries no real-world monetary value.</p>
    </article>
  </LandingLayout>
</template>
