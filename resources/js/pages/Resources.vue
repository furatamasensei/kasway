<script setup lang="ts">
import { Head, Link } from "@inertiajs/vue3";
import LandingLayout from "@/layouts/LandingLayout.vue";

const items = [
  { title: "Documentation (EN)", href: "/en/getting-started/introduction", desc: "Full English guide to KPR-1, APIs, and operations." },
  { title: "Dokumentasi (ID)", href: "/id/getting-started/introduction", desc: "Panduan lengkap dalam Bahasa Indonesia." },
  { title: "API Reference", href: "/api-reference", desc: "Interactive Scalar OpenAPI 3.1 reference.", external: true },
  { title: "Blog", href: "/blog", desc: "Architecture notes and release updates." },
];
</script>

<template>
  <Head>
    <title>Resources</title>
    <meta name="description" content="Guides, specifications, SDKs, and API references for Kasway." />
  </Head>
  <LandingLayout>
    <section class="mx-auto max-w-5xl px-4 py-20 sm:px-6">
      <p class="text-xs font-semibold uppercase tracking-wider text-primary">Resources</p>
      <h1 class="mt-2 text-4xl font-bold tracking-tight">Everything to ship faster</h1>
      <div class="mt-10 grid gap-6 sm:grid-cols-2">
        <template v-for="item in items" :key="item.href">
          <a v-if="item.external" :href="item.href" class="rounded-xl border border-border bg-card p-6 hover:border-primary/40">
            <h2 class="text-lg font-semibold">{{ item.title }}</h2>
            <p class="mt-2 text-sm text-muted-foreground">{{ item.desc }}</p>
          </a>
          <Link v-else :href="item.href" class="rounded-xl border border-border bg-card p-6 hover:border-primary/40">
            <h2 class="text-lg font-semibold">{{ item.title }}</h2>
            <p class="mt-2 text-sm text-muted-foreground">{{ item.desc }}</p>
          </Link>
        </template>
      </div>
    </section>
  </LandingLayout>
</template>
