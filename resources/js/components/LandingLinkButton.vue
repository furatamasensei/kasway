<script setup lang="ts">
import { Link } from "@inertiajs/vue3";

withDefaults(
  defineProps<{
    href: string;
    variant?: "default" | "outline";
    external?: boolean;
  }>(),
  { variant: "default", external: false },
);
</script>

<template>
  <a
    v-if="external"
    :href="href"
    class="inline-flex h-10 items-center justify-center gap-2 rounded-full px-5 text-sm font-medium transition"
    :class="
      variant === 'outline'
        ? 'border border-border text-foreground hover:bg-accent'
        : 'bg-primary text-primary-foreground hover:opacity-90'
    "
  >
    <slot />
  </a>
  <Link
    v-else
    :href="href"
    class="inline-flex h-10 items-center justify-center gap-2 rounded-full px-5 text-sm font-medium transition"
    :class="
      variant === 'outline'
        ? 'border border-border text-foreground hover:bg-accent'
        : 'bg-primary text-primary-foreground hover:opacity-90'
    "
  >
    <slot />
  </Link>
</template>
