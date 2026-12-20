<script setup lang="ts">
import { computed } from "vue";
import { Head, Link } from "@inertiajs/vue3";
import { marked } from "marked";
import DocsLayout, { type DocNavItem, type DocNavSection } from "@/layouts/DocsLayout.vue";

interface DocPage {
  locale: string;
  slug: string;
  title: string;
  description: string;
  markdown: string;
  nav: DocNavSection[];
  prev: DocNavItem | null;
  next: DocNavItem | null;
  alternate_href: string | null;
}

const props = defineProps<{ doc: DocPage }>();

const html = computed(() => {
  const rendered = marked.parse(props.doc.markdown, { async: false }) as string;
  const locale = props.doc.locale;
  return rendered.replace(
    /href="\/(getting-started|payments|operations|reference)(\/[^"]*)?"/g,
    (_, section: string, rest?: string) => `href="/${locale}/${section}${rest ?? ""}"`,
  );
});
</script>

<template>
  <Head>
    <title>{{ doc.title }} — Docs</title>
    <meta v-if="doc.description" name="description" :content="doc.description" />
  </Head>

  <DocsLayout
    :locale="doc.locale"
    :active-slug="doc.slug"
    :nav="doc.nav"
    :alternate-href="doc.alternate_href"
  >
    <article class="max-w-3xl pb-16">
      <header class="mb-8 border-b border-border pb-6">
        <h1 class="text-3xl font-bold tracking-tight sm:text-4xl">{{ doc.title }}</h1>
        <p v-if="doc.description" class="mt-3 text-base text-muted-foreground">
          {{ doc.description }}
        </p>
      </header>

      <div
        class="prose prose-neutral dark:prose-invert max-w-none prose-headings:scroll-mt-20 prose-a:text-primary prose-pre:border prose-pre:border-border prose-pre:bg-card"
        v-html="html"
      />

      <nav
        v-if="doc.prev || doc.next"
        class="mt-12 grid gap-4 border-t border-border pt-6 sm:grid-cols-2"
      >
        <Link
          v-if="doc.prev"
          :href="doc.prev.href"
          class="rounded-lg border border-border bg-card p-4 transition hover:border-primary/40"
        >
          <div class="text-xs text-muted-foreground">Previous</div>
          <div class="mt-1 text-sm font-medium">{{ doc.prev.title }}</div>
        </Link>
        <div v-else />

        <Link
          v-if="doc.next"
          :href="doc.next.href"
          class="rounded-lg border border-border bg-card p-4 text-right transition hover:border-primary/40"
        >
          <div class="text-xs text-muted-foreground">Next</div>
          <div class="mt-1 text-sm font-medium">{{ doc.next.title }}</div>
        </Link>
      </nav>
    </article>
  </DocsLayout>
</template>
