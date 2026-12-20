<script setup lang="ts">
withDefaults(defineProps<{ as?: string }>(), { as: "section" });
</script>

<template>
  <component :is="as" class="max-w-7xl mx-auto border-x">
    <slot />
  </component>
</template>
