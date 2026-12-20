<script setup lang="ts">
import { Head } from "@inertiajs/vue3";
import LandingLayout from "@/layouts/LandingLayout.vue";
</script>

<template>
  <Head>
    <title>Maintenance</title>
    <meta name="robots" content="noindex" />
  </Head>
  <LandingLayout>
    <section class="mx-auto max-w-2xl px-4 py-28 text-center sm:px-6">
      <h1 class="text-3xl font-bold tracking-tight">Scheduled Maintenance</h1>
      <p class="mt-4 text-muted-foreground">
        We are performing routine maintenance. Existing Kaspa covenants remain unaffected and continue to settle on-chain.
      </p>
    </section>
  </LandingLayout>
</template>
