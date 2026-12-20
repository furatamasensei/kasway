<script setup lang="ts">
import { computed } from "vue";
import { Head, Link } from "@inertiajs/vue3";
import { marked } from "marked";
import LandingLayout from "@/layouts/LandingLayout.vue";

interface BlogPost {
  slug: string;
  title: string;
  description: string;
  date: string;
  author: string;
  category: string;
  markdown: string;
}

const props = defineProps<{ post: BlogPost }>();
const html = computed(() => marked.parse(props.post.markdown, { async: false }) as string);
</script>

<template>
  <Head>
    <title>{{ post.title }}</title>
    <meta v-if="post.description" name="description" :content="post.description" />
  </Head>
  <LandingLayout>
    <article class="mx-auto max-w-3xl px-4 py-16 sm:px-6">
      <Link href="/blog" class="text-sm text-muted-foreground hover:text-foreground">← Back to Blog</Link>
      <header class="mt-6 border-b border-border pb-6">
        <div class="flex items-center gap-3 text-xs text-muted-foreground">
          <span class="rounded bg-primary/15 px-2 py-0.5 font-medium text-primary">{{ post.category }}</span>
          <span v-if="post.date">{{ post.date }}</span>
          <span>{{ post.author }}</span>
        </div>
        <h1 class="mt-4 text-3xl font-bold tracking-tight sm:text-4xl">{{ post.title }}</h1>
        <p v-if="post.description" class="mt-3 text-base text-muted-foreground">{{ post.description }}</p>
      </header>
      <div
        class="prose prose-neutral dark:prose-invert mt-8 max-w-none prose-a:text-primary"
        v-html="html"
      />
    </article>
  </LandingLayout>
</template>
