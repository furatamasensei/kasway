<script setup lang="ts">
import type { Component } from "vue";
import { Link } from "@inertiajs/vue3";
import { ArrowUpRightIcon } from "lucide-vue-next";

defineProps<{
  icon: Component;
  title: string;
  description: string;
  href?: string;
  external?: boolean;
  arrow?: boolean;
}>();
</script>

<template>
  <a
    v-if="href && external"
    :href="href"
    class="group p-5 md:p-8 flex flex-col gap-3 transition-colors hover:bg-input/30"
  >
    <div class="flex items-center justify-between">
      <component :is="icon" class="size-6 text-primary" />
      <ArrowUpRightIcon
        v-if="arrow"
        class="size-4 text-muted-foreground opacity-0 group-hover:opacity-100 transition-opacity"
      />
    </div>
    <div class="text-xl text-foreground" :class="arrow ? 'mt-2' : ''">{{ title }}</div>
    <p class="text-muted-foreground text-sm leading-relaxed">{{ description }}</p>
  </a>
  <Link
    v-else-if="href"
    :href="href"
    class="group p-5 md:p-8 flex flex-col gap-3 transition-colors hover:bg-input/30"
  >
    <div class="flex items-center justify-between">
      <component :is="icon" class="size-6 text-primary" />
      <ArrowUpRightIcon
        v-if="arrow"
        class="size-4 text-muted-foreground opacity-0 group-hover:opacity-100 transition-opacity"
      />
    </div>
    <div class="text-xl text-foreground" :class="arrow ? 'mt-2' : ''">{{ title }}</div>
    <p class="text-muted-foreground text-sm leading-relaxed">{{ description }}</p>
  </Link>
  <div v-else class="group p-5 md:p-8 flex flex-col gap-3">
    <div class="flex items-center justify-between">
      <component :is="icon" class="size-6 text-primary" />
    </div>
    <div class="text-xl text-foreground">{{ title }}</div>
    <p class="text-muted-foreground text-sm leading-relaxed">{{ description }}</p>
  </div>
</template>
