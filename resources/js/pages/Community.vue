<script setup lang="ts">
import { Head, Link } from "@inertiajs/vue3";
import LandingLayout from "@/layouts/LandingLayout.vue";
</script>

<template>
  <Head>
    <title>Community</title>
    <meta name="description" content="Connect with Kasway builders, wallet teams, and Kaspa merchants." />
  </Head>
  <LandingLayout>
    <section class="mx-auto max-w-4xl px-4 py-20 sm:px-6">
      <p class="text-xs font-semibold uppercase tracking-wider text-primary">Community</p>
      <h1 class="mt-2 text-4xl font-bold tracking-tight">Build the Kaspa commerce ecosystem</h1>
      <p class="mt-4 text-muted-foreground">
        Contribute to the KPR-1 specification, explore our open SDKs, and share integration feedback on GitHub.
      </p>
      <div class="mt-8 flex flex-wrap gap-4">
        <a
          href="https://github.com/furatamasensei/kasway"
          class="inline-flex h-10 items-center rounded-lg bg-primary px-5 text-sm font-medium text-primary-foreground"
        >
          GitHub Repository
        </a>
        <Link href="/en/payments/wallet-conformance" class="inline-flex h-10 items-center rounded-lg border border-border px-5 text-sm font-medium hover:bg-accent">
          Wallet Conformance
        </Link>
      </div>
    </section>
  </LandingLayout>
</template>
