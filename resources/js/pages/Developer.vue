<script setup lang="ts">
import { Head, Link } from "@inertiajs/vue3";
import LandingLayout from "@/layouts/LandingLayout.vue";

const resources = [
  {
    title: "Documentation (EN)",
    description: "Getting started, KPR-1 payment flows, webhooks, security model, and API reference guides.",
    href: "/en/getting-started/introduction",
  },
  {
    title: "Dokumentasi (ID)",
    description: "Panduan lengkap Kasway dalam Bahasa Indonesia mulai dari pengenalan hingga integrasi.",
    href: "/id/getting-started/introduction",
  },
  {
    title: "Scalar API Reference",
    description: "Interactive OpenAPI 3.1 explorer covering all 100 paths and 131 operations.",
    href: "/api-reference",
    external: true,
  },
  {
    title: "Sandbox Environment",
    description: "Live tn10 testnet API at https://api-sandbox.kasway.xyz/api with public /api/openapi.json.",
    href: "https://api-sandbox.kasway.xyz/docs",
    external: true,
  },
];
</script>

<template>
  <Head>
    <title>Developers</title>
    <meta name="description" content="Developer hub, OpenAPI 3.1 specification, SDKs, and sandbox endpoints for Kasway." />
  </Head>
  <LandingLayout>
    <section class="mx-auto max-w-5xl px-4 py-20 sm:px-6">
      <p class="text-xs font-semibold uppercase tracking-wider text-primary">Developers</p>
      <h1 class="mt-2 text-4xl font-bold tracking-tight">Build with KPR-1 & Kasway API</h1>
      <p class="mt-4 max-w-2xl text-muted-foreground">
        Everything is generated from a single OpenAPI 3.1 source of truth. Verify intents locally, listen to signed webhooks, and never touch custody.
      </p>
      <div class="mt-10 grid gap-6 sm:grid-cols-2">
        <template v-for="item in resources" :key="item.title">
          <a
            v-if="item.external"
            :href="item.href"
            class="rounded-xl border border-border bg-card p-6 transition hover:border-primary/40"
          >
            <h2 class="text-lg font-semibold">{{ item.title }}</h2>
            <p class="mt-2 text-sm text-muted-foreground">{{ item.description }}</p>
          </a>
          <Link
            v-else
            :href="item.href"
            class="rounded-xl border border-border bg-card p-6 transition hover:border-primary/40"
          >
            <h2 class="text-lg font-semibold">{{ item.title }}</h2>
            <p class="mt-2 text-sm text-muted-foreground">{{ item.description }}</p>
          </Link>
        </template>
      </div>
    </section>
  </LandingLayout>
</template>
