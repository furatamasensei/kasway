<script setup lang="ts">
withDefaults(defineProps<{ tone?: "muted" | "primary" }>(), { tone: "muted" });
</script>

<template>
  <div
    class="text-sm uppercase tracking-widest"
    :class="tone === 'primary' ? 'text-primary' : 'opacity-50'"
  >
    <slot />
  </div>
</template>
