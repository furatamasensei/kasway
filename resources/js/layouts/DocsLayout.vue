<script setup lang="ts">
import { Link } from "@inertiajs/vue3";

export interface DocNavItem {
  title: string;
  slug: string;
  href: string;
  description?: string | null;
}

export interface DocNavSection {
  title: string;
  key: string;
  items: DocNavItem[];
}

defineProps<{
  locale: string;
  activeSlug: string;
  nav: DocNavSection[];
  alternateHref?: string | null;
}>();
</script>

<template>
  <div class="min-h-screen flex flex-col bg-background text-foreground">
    <header class="sticky top-0 z-40 border-b border-border bg-background/90 backdrop-blur-md">
      <div class="mx-auto flex h-14 max-w-7xl items-center justify-between px-4 sm:px-6">
        <div class="flex items-center gap-6">
          <Link href="/" class="flex items-center gap-2 font-semibold">
            <img src="/kasway-logo-light.svg" alt="Kasway" class="h-6 w-auto hidden dark:block" />
            <img src="/kasway-logo-dark.svg" alt="Kasway" class="h-6 w-auto dark:hidden" />
          </Link>
          <span class="rounded-md bg-primary/15 px-2 py-0.5 text-xs font-medium text-primary">
            Docs
          </span>
        </div>
        <div class="flex items-center gap-4 text-sm">
          <a href="/api-reference" class="text-muted-foreground transition hover:text-foreground">
            API Reference
          </a>
          <Link
            v-if="alternateHref"
            :href="alternateHref"
            class="rounded-md border border-border px-2.5 py-1 text-xs font-medium transition hover:bg-accent"
          >
            {{ locale === "en" ? "Bahasa Indonesia" : "English" }}
          </Link>
          <Link href="/access" class="hidden sm:inline-flex h-8 items-center rounded-md bg-primary px-3 text-xs font-medium text-primary-foreground">
            Get Access
          </Link>
        </div>
      </div>
    </header>

    <div class="mx-auto flex w-full max-w-7xl flex-1 gap-8 px-4 py-8 sm:px-6">
      <aside class="hidden lg:block w-64 shrink-0">
        <nav class="sticky top-22 max-h-[calc(100vh-6rem)] overflow-y-auto pr-4 space-y-6">
          <div v-for="section in nav" :key="section.key">
            <h3 class="mb-2 text-xs font-semibold uppercase tracking-wider text-muted-foreground">
              {{ section.title }}
            </h3>
            <ul class="space-y-1">
              <li v-for="item in section.items" :key="item.slug">
                <Link
                  :href="item.href"
                  class="block rounded-md px-2.5 py-1.5 text-sm transition-colors"
                  :class="
                    item.slug === activeSlug
                      ? 'bg-primary/15 font-medium text-primary'
                      : 'text-muted-foreground hover:bg-accent hover:text-foreground'
                  "
                >
                  {{ item.title }}
                </Link>
              </li>
            </ul>
          </div>
        </nav>
      </aside>

      <main class="min-w-0 flex-1">
        <slot />
      </main>
    </div>
  </div>
</template>
