<script setup lang="ts">
import { Head } from "@inertiajs/vue3";
import LandingLayout from "@/layouts/LandingLayout.vue";
</script>

<template>
  <Head>
    <title>Privacy Policy</title>
    <meta name="description" content="How Kasway handles merchant account data and public blockchain records." />
  </Head>
  <LandingLayout>
    <article class="prose prose-neutral dark:prose-invert mx-auto max-w-3xl px-4 py-20 sm:px-6">
      <h1>Privacy Policy</h1>
      <p>We collect only the merchant account and store metadata required to generate invoices, deliver signed webhooks, and operate your API keys.</p>
      <h2>Private Keys</h2>
      <p>Kasway never asks for, receives, or stores wallet seed phrases or private keys.</p>
      <h2>On-Chain Data</h2>
      <p>Transactions broadcasted to the Kaspa network are permanently public by nature of the blockchain.</p>
    </article>
  </LandingLayout>
</template>
