<script setup lang="ts">
defineProps<{
  title: string;
  subtitle?: string;
}>();
</script>

<template>
  <section class="max-w-7xl mx-auto border-x px-4 md:px-8 pt-28 md:pt-40 pb-12 md:pb-16">
    <div class="max-w-3xl flex flex-col gap-5">
      <h1 class="text-3xl md:text-5xl leading-tight tracking-tight text-foreground">
        <slot name="title">{{ title }}</slot>
      </h1>
      <p v-if="subtitle" class="text-lg text-muted-foreground leading-relaxed max-w-2xl">
        {{ subtitle }}
      </p>
      <div v-if="$slots.actions" class="flex flex-wrap items-center gap-3 mt-2">
        <slot name="actions" />
      </div>
    </div>
  </section>
</template>
