<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";

const props = defineProps<{
  code: string;
}>();

const colorMode = useColorMode();
const { locale } = useI18n();
const svg = ref("");
const error = ref<string | null>(null);
const isOpen = ref(false);
const zoom = ref(1);
const isPanning = ref(false);
const panEl = ref<HTMLElement | null>(null);
const renderId = `kasway-mermaid-${Math.random().toString(36).slice(2)}`;
let renderVersion = 0;
let isUnmounted = false;
let panStartX = 0;
let panStartY = 0;
let panStartLeft = 0;
let panStartTop = 0;

const ZOOM_MIN = 0.5;
const ZOOM_MAX = 3;
const ZOOM_STEP = 0.25;

const LABELS: Record<
  string,
  {
    expand: string;
    expandTitle: string;
    diagram: string;
    zoomOut: string;
    resetZoom: string;
    zoomIn: string;
    close: string;
    error: string;
    loading: string;
  }
> = {
  en: {
    expand: "Click to expand",
    expandTitle: "Click to view larger diagram",
    diagram: "Diagram",
    zoomOut: "Zoom out",
    resetZoom: "Reset zoom",
    zoomIn: "Zoom in",
    close: "Close",
    error: "Unable to render diagram.",
    loading: "Rendering diagram...",
  },
  id: {
    expand: "Klik untuk perbesar",
    expandTitle: "Klik untuk melihat diagram lebih besar",
    diagram: "Diagram",
    zoomOut: "Perkecil",
    resetZoom: "Reset zoom",
    zoomIn: "Perbesar",
    close: "Tutup",
    error: "Gagal merender diagram.",
    loading: "Merender diagram...",
  },
};

const t = computed(() => LABELS[locale.value] ?? LABELS.en);

const isDark = computed(() => colorMode.value === "dark");

const lightTheme = {
  background: "transparent",
  primaryColor: "#eefbf3",
  primaryBorderColor: "#21995a",
  primaryTextColor: "#103e29",
  secondaryColor: "#f4f4f5",
  tertiaryColor: "#ffffff",
  actorBkg: "#eefbf3",
  actorBorder: "#21995a",
  actorTextColor: "#103e29",
  actorLineColor: "#a1a1aa",
  signalColor: "#177747",
  signalTextColor: "#18181b",
  noteBkgColor: "#f4f4f5",
  noteBorderColor: "#d4d4d8",
  noteTextColor: "#18181b",
  activationBkgColor: "#d5f5e0",
  activationBorderColor: "#21995a",
  sequenceNumberColor: "#ffffff",
};

const darkTheme = {
  background: "transparent",
  primaryColor: "#103e29",
  primaryBorderColor: "#43bf75",
  primaryTextColor: "#eefbf3",
  secondaryColor: "#27272a",
  tertiaryColor: "#18181b",
  actorBkg: "#103e29",
  actorBorder: "#43bf75",
  actorTextColor: "#eefbf3",
  actorLineColor: "#71717a",
  signalColor: "#7ad89f",
  signalTextColor: "#f4f4f5",
  noteBkgColor: "#27272a",
  noteBorderColor: "#52525b",
  noteTextColor: "#f4f4f5",
  activationBkgColor: "#114b30",
  activationBorderColor: "#43bf75",
  sequenceNumberColor: "#18181b",
};

function openLightbox() {
  zoom.value = 1;
  isOpen.value = true;
}

function closeLightbox() {
  isOpen.value = false;
}

function zoomIn() {
  zoom.value = Math.min(ZOOM_MAX, Math.round((zoom.value + ZOOM_STEP) * 100) / 100);
}

function zoomOut() {
  zoom.value = Math.max(ZOOM_MIN, Math.round((zoom.value - ZOOM_STEP) * 100) / 100);
}

function resetZoom() {
  zoom.value = 1;
}

function onPanStart(event: PointerEvent) {
  if (!panEl.value || event.button !== 0) return;
  isPanning.value = true;
  panStartX = event.clientX;
  panStartY = event.clientY;
  panStartLeft = panEl.value.scrollLeft;
  panStartTop = panEl.value.scrollTop;
  panEl.value.setPointerCapture(event.pointerId);
}

function onPanMove(event: PointerEvent) {
  if (!isPanning.value || !panEl.value) return;
  panEl.value.scrollLeft = panStartLeft - (event.clientX - panStartX);
  panEl.value.scrollTop = panStartTop - (event.clientY - panStartY);
}

function onPanEnd(event: PointerEvent) {
  if (!isPanning.value) return;
  isPanning.value = false;
  panEl.value?.releasePointerCapture?.(event.pointerId);
}

function onKeyDown(event: KeyboardEvent) {
  if (event.key === "Escape" && isOpen.value) {
    closeLightbox();
  }
}

async function renderDiagram() {
  if (!props.code.trim()) {
    svg.value = "";
    return;
  }

  const currentVersion = ++renderVersion;
  error.value = null;

  try {
    const { default: mermaid } = await import("mermaid");
    mermaid.initialize({
      startOnLoad: false,
      securityLevel: "strict",
      theme: "base",
      themeVariables: isDark.value ? darkTheme : lightTheme,
      sequence: {
        mirrorActors: false,
        useMaxWidth: true,
      },
    });
    const result = await mermaid.render(`${renderId}-${currentVersion}`, props.code);
    if (!isUnmounted && currentVersion === renderVersion) {
      svg.value = result.svg;
    }
  } catch (err) {
    if (!isUnmounted && currentVersion === renderVersion) {
      svg.value = "";
      error.value = err instanceof Error ? err.message : "Unable to render diagram.";
    }
  }
}

onMounted(() => {
  window.addEventListener("keydown", onKeyDown);
  renderDiagram();
});

onBeforeUnmount(() => {
  isUnmounted = true;
  window.removeEventListener("keydown", onKeyDown);
});

watch(
  () => [props.code, colorMode.value],
  () => {
    isOpen.value = false;
    renderDiagram();
  },
);
</script>

<template>
  <figure class="my-6 overflow-x-auto rounded-lg border border-default bg-elevated/50 p-4 sm:p-6">
    <ClientOnly>
      <button
        v-if="svg"
        type="button"
        class="mermaid-diagram group relative block w-full cursor-zoom-in border-0 bg-transparent p-0 text-start focus:outline-none"
        :title="t.expandTitle"
        :aria-label="t.expandTitle"
        @click="openLightbox"
      >
        <span
          aria-hidden="true"
          class="pointer-events-none absolute right-2 top-2 rounded-md border border-default bg-default/90 px-2 py-1 text-xs text-muted opacity-75 transition group-hover:opacity-100"
        >
          {{ t.expand }}
        </span>
        <span class="flex justify-center" v-html="svg" />
      </button>
      <div v-else-if="error" class="space-y-2">
        <p class="text-sm font-medium text-error">{{ t.error }}</p>
        <pre class="overflow-x-auto rounded bg-muted p-3 text-xs"><code>{{ code }}</code></pre>
      </div>
      <div v-else class="text-sm text-muted">{{ t.loading }}</div>

      <Teleport to="body">
        <div
          v-if="isOpen"
          class="fixed inset-0 z-[100] flex items-center justify-center bg-black/75 p-4 backdrop-blur-sm"
          role="dialog"
          aria-modal="true"
          :aria-label="t.diagram"
          @click.self="closeLightbox"
        >
          <div class="flex max-h-[90vh] w-full max-w-6xl flex-col overflow-hidden rounded-xl border border-default bg-default shadow-2xl">
            <div class="flex items-center justify-between border-b border-default px-4 py-3">
              <span class="text-sm font-semibold">{{ t.diagram }}</span>
              <div class="flex items-center gap-1.5">
                <button
                  type="button"
                  class="rounded border border-default px-2.5 py-1 text-xs hover:bg-elevated disabled:opacity-40"
                  :disabled="zoom <= ZOOM_MIN"
                  :aria-label="t.zoomOut"
                  @click="zoomOut"
                >
                  −
                </button>
                <button
                  type="button"
                  class="min-w-[3.5rem] rounded border border-default px-2 py-1 text-xs tabular-nums hover:bg-elevated"
                  :aria-label="t.resetZoom"
                  @click="resetZoom"
                >
                  {{ Math.round(zoom * 100) }}%
                </button>
                <button
                  type="button"
                  class="rounded border border-default px-2.5 py-1 text-xs hover:bg-elevated disabled:opacity-40"
                  :disabled="zoom >= ZOOM_MAX"
                  :aria-label="t.zoomIn"
                  @click="zoomIn"
                >
                  +
                </button>
                <button
                  type="button"
                  class="ml-2 rounded border border-default px-2.5 py-1 text-xs hover:bg-elevated"
                  :aria-label="t.close"
                  @click="closeLightbox"
                >
                  {{ t.close }}
                </button>
              </div>
            </div>
            <div
              ref="panEl"
              class="mermaid-pan overflow-auto p-6"
              :class="isPanning ? 'cursor-grabbing' : 'cursor-grab'"
              @pointerdown="onPanStart"
              @pointermove="onPanMove"
              @pointerup="onPanEnd"
              @pointercancel="onPanEnd"
            >
              <div
                class="mermaid-lightbox-svg mx-auto w-max select-none"
                :style="{ width: `${Math.round(1000 * zoom)}px` }"
                v-html="svg"
              />
            </div>
          </div>
        </div>
      </Teleport>
    </ClientOnly>
  </figure>
</template>

<style scoped>
.mermaid-diagram :deep(svg) {
  max-width: 100%;
  height: auto;
}
.mermaid-lightbox-svg :deep(svg) {
  width: 100%;
  height: auto;
  max-width: none;
}
.mermaid-pan {
  touch-action: none;
}
.mermaid-diagram :deep(text),
.mermaid-lightbox-svg :deep(text) {
  font-family: var(--font-sans);
}
</style>
