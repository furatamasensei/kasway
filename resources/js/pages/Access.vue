<script setup lang="ts">
import { Head } from "@inertiajs/vue3";
import LandingLayout from "@/layouts/LandingLayout.vue";
</script>

<template>
  <Head>
    <title>Early Access</title>
    <meta name="description" content="Get started with Kasway sandbox API and official SDKs." />
  </Head>
  <LandingLayout>
    <section class="mx-auto max-w-3xl px-4 py-20 text-center sm:px-6">
      <p class="text-xs font-semibold uppercase tracking-wider text-primary">Access</p>
      <h1 class="mt-2 text-4xl font-bold tracking-tight">Start integrating on tn10 today</h1>
      <p class="mx-auto mt-4 max-w-xl text-muted-foreground">
        The public sandbox API is live at <code>https://api-sandbox.kasway.xyz/api</code>. Explore the OpenAPI 3.1 spec, read the docs, and install the official SDK for your stack.
      </p>
      <div class="mt-8 flex flex-wrap justify-center gap-4">
        <a href="https://docs.kasway.xyz/en/getting-started/tutorial" class="inline-flex h-11 items-center rounded-lg bg-primary px-6 text-sm font-medium text-primary-foreground">
          Follow the Tutorial
        </a>
        <a href="/api-reference" class="inline-flex h-11 items-center rounded-lg border border-border px-6 text-sm font-medium hover:bg-accent">
          Open API Reference
        </a>
      </div>
    </section>
  </LandingLayout>
</template>
