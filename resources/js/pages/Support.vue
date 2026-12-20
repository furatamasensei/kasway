<script setup lang="ts">
import { Head } from "@inertiajs/vue3";
import LandingLayout from "@/layouts/LandingLayout.vue";
</script>

<template>
  <Head>
    <title>Support</title>
    <meta name="description" content="Troubleshooting guides and support channels for Kasway merchants and developers." />
  </Head>
  <LandingLayout>
    <section class="mx-auto max-w-4xl px-4 py-20 sm:px-6">
      <p class="text-xs font-semibold uppercase tracking-wider text-primary">Support</p>
      <h1 class="mt-2 text-4xl font-bold tracking-tight">Need help with an integration?</h1>
      <p class="mt-4 text-muted-foreground">
        Check our troubleshooting guide for payment observation and webhook signature checks, or open an issue on GitHub.
      </p>
      <div class="mt-8 flex flex-wrap gap-4">
        <a href="https://docs.kasway.xyz/en/operations/troubleshooting-payments-webhooks" class="inline-flex h-10 items-center rounded-lg bg-primary px-5 text-sm font-medium text-primary-foreground">
          Troubleshooting Guide
        </a>
        <a href="https://github.com/furatamasensei/kasway/issues" class="inline-flex h-10 items-center rounded-lg border border-border px-5 text-sm font-medium hover:bg-accent">
          GitHub Issues
        </a>
      </div>
    </section>
  </LandingLayout>
</template>
