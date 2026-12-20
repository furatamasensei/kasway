<script setup lang="ts">
import { Head, Link } from "@inertiajs/vue3";
import LandingLayout from "@/layouts/LandingLayout.vue";

interface BlogSummary {
  slug: string;
  title: string;
  description: string;
  date: string;
  author: string;
  category: string;
}

defineProps<{ posts: BlogSummary[] }>();
</script>

<template>
  <Head>
    <title>Blog</title>
    <meta name="description" content="Engineering notes, protocol updates, and product announcements from Kasway." />
  </Head>
  <LandingLayout>
    <section class="mx-auto max-w-4xl px-4 py-20 sm:px-6">
      <p class="text-xs font-semibold uppercase tracking-wider text-primary">Blog</p>
      <h1 class="mt-2 text-4xl font-bold tracking-tight">Notes from the rail</h1>
      <div class="mt-10 space-y-6">
        <Link
          v-for="post in posts"
          :key="post.slug"
          :href="`/blog/${post.slug}`"
          class="block rounded-xl border border-border bg-card p-6 transition hover:border-primary/40"
        >
          <div class="flex items-center gap-3 text-xs text-muted-foreground">
            <span class="rounded bg-primary/15 px-2 py-0.5 font-medium text-primary">{{ post.category }}</span>
            <span v-if="post.date">{{ post.date }}</span>
            <span>{{ post.author }}</span>
          </div>
          <h2 class="mt-3 text-xl font-semibold">{{ post.title }}</h2>
          <p v-if="post.description" class="mt-2 text-sm text-muted-foreground">{{ post.description }}</p>
        </Link>
      </div>
    </section>
  </LandingLayout>
</template>
