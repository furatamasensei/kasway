<script setup lang="ts">
import { computed, ref } from "vue";
import MermaidDiagram from "./MermaidDiagram.vue";

const props = withDefaults(
  defineProps<{
    code?: string;
    language?: string | null;
    filename?: string | null;
    highlights?: number[];
    meta?: string | null;
    class?: string | null;
  }>(),
  {
    code: "",
    language: null,
    filename: null,
    highlights: () => [],
    meta: null,
    class: null,
  },
);

const copied = ref(false);
const { locale } = useI18n();
const copyLabel = computed(() =>
  locale.value === "id"
    ? copied.value
      ? "Tersalin"
      : "Salin"
    : copied.value
      ? "Copied"
      : "Copy",
);
let resetTimer: ReturnType<typeof setTimeout> | null = null;

async function copy() {
  try {
    await navigator.clipboard.writeText(props.code || "");
    copied.value = true;
    if (resetTimer) clearTimeout(resetTimer);
    resetTimer = setTimeout(() => {
      copied.value = false;
    }, 1600);
  } catch {
    // Ignore clipboard failures outside secure contexts.
  }
}

const langLabel = computed(() => {
  if (!props.language) return "";
  const map: Record<string, string> = {
    js: "JavaScript",
    javascript: "JavaScript",
    ts: "TypeScript",
    typescript: "TypeScript",
    json: "JSON",
    bash: "Bash",
    shell: "Shell",
    sh: "Shell",
    yaml: "YAML",
    yml: "YAML",
    html: "HTML",
    css: "CSS",
    vue: "Vue",
    rust: "Rust",
    go: "Go",
    dart: "Dart",
    text: "Text",
  };
  return map[props.language.toLowerCase()] ?? props.language.toUpperCase();
});

const showHeader = computed(() => Boolean(props.filename || langLabel.value));
</script>

<template>
  <MermaidDiagram v-if="language === 'mermaid'" :code="code" />
  <div v-else class="group relative my-5 overflow-hidden rounded-lg border border-default bg-elevated/60">
    <div
      v-if="showHeader"
      class="flex items-center justify-between gap-2 border-b border-default bg-muted/40 px-4 py-2"
    >
      <div class="flex min-w-0 items-center gap-2 text-xs text-muted">
        <span class="truncate font-medium text-highlighted">{{ filename || langLabel }}</span>
        <span v-if="filename && langLabel" class="shrink-0 opacity-70">{{ langLabel }}</span>
      </div>
      <button
        type="button"
        class="inline-flex shrink-0 items-center gap-1 rounded px-2 py-1 text-xs text-muted transition hover:bg-default hover:text-highlighted"
        :aria-label="copyLabel"
        @click="copy"
      >
        {{ copyLabel }}
      </button>
    </div>
    <button
      v-else
      type="button"
      class="absolute right-2 top-2 z-10 rounded border border-default bg-default/90 px-2 py-1 text-xs text-muted opacity-0 transition hover:text-highlighted group-hover:opacity-100"
      :aria-label="copyLabel"
      @click="copy"
    >
      {{ copyLabel }}
    </button>
    <pre :class="props.class" class="!m-0 overflow-x-auto !bg-transparent p-4 text-sm leading-relaxed"><slot /></pre>
  </div>
</template>
