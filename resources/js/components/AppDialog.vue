<script setup lang="ts">
import { onBeforeUnmount, watch } from "vue";
import { XIcon } from "lucide-vue-next";

const props = withDefaults(
  defineProps<{
    open: boolean;
    title: string;
    description?: string;
    maxWidth?: string;
  }>(),
  {
    description: "",
    maxWidth: "max-w-xl",
  },
);

const emit = defineEmits<{
  (e: "update:open", value: boolean): void;
  (e: "close"): void;
}>();

function close() {
  emit("update:open", false);
  emit("close");
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === "Escape" && props.open) {
    close();
  }
}

watch(
  () => props.open,
  (isOpen) => {
    if (typeof document === "undefined") return;
    if (isOpen) {
      document.addEventListener("keydown", onKeydown);
      document.body.style.overflow = "hidden";
    } else {
      document.removeEventListener("keydown", onKeydown);
      document.body.style.overflow = "";
    }
  },
  { immediate: true },
);

onBeforeUnmount(() => {
  if (typeof document === "undefined") return;
  document.removeEventListener("keydown", onKeydown);
  document.body.style.overflow = "";
});
</script>

<template>
  <Teleport to="body">
    <Transition name="dialog">
      <div
        v-if="open"
        class="fixed inset-0 z-50 flex items-center justify-center p-4"
        role="dialog"
        aria-modal="true"
        :aria-label="title"
      >
        <div class="dialog-backdrop absolute inset-0 bg-background/80 backdrop-blur-sm" @click="close" />
        <div
          class="dialog-panel relative z-10 flex max-h-[90vh] w-full flex-col border border-border bg-card shadow-2xl"
          :class="maxWidth"
        >
          <div class="flex items-start justify-between gap-4 border-b border-border px-6 py-4">
            <div class="min-w-0">
              <h2 class="text-base font-semibold tracking-tight">{{ title }}</h2>
              <p v-if="description" class="mt-1 text-xs text-muted-foreground">{{ description }}</p>
            </div>
            <button
              type="button"
              class="inline-flex size-8 shrink-0 items-center justify-center rounded-full border border-border text-muted-foreground transition hover:bg-accent hover:text-foreground"
              aria-label="Close dialog"
              @click="close"
            >
              <XIcon class="size-4" />
            </button>
          </div>
          <div class="overflow-y-auto px-6 py-5">
            <slot />
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.dialog-enter-active,
.dialog-leave-active {
  transition: opacity 200ms cubic-bezier(0.16, 1, 0.3, 1);
}

.dialog-enter-active .dialog-backdrop,
.dialog-leave-active .dialog-backdrop {
  transition: opacity 200ms ease-out;
}

.dialog-enter-active .dialog-panel {
  transition:
    opacity 220ms cubic-bezier(0.16, 1, 0.3, 1),
    transform 220ms cubic-bezier(0.16, 1, 0.3, 1);
}

.dialog-leave-active .dialog-panel {
  transition:
    opacity 150ms cubic-bezier(0.4, 0, 1, 1),
    transform 150ms cubic-bezier(0.4, 0, 1, 1);
}

.dialog-enter-from .dialog-backdrop,
.dialog-leave-to .dialog-backdrop {
  opacity: 0;
}

.dialog-enter-from .dialog-panel {
  opacity: 0;
  transform: translateY(10px) scale(0.96);
}

.dialog-leave-to .dialog-panel {
  opacity: 0;
  transform: translateY(6px) scale(0.97);
}

@media (prefers-reduced-motion: reduce) {
  .dialog-enter-active,
  .dialog-leave-active,
  .dialog-enter-active .dialog-backdrop,
  .dialog-leave-active .dialog-backdrop,
  .dialog-enter-active .dialog-panel,
  .dialog-leave-active .dialog-panel {
    transition-duration: 0.01ms;
  }
}
</style>
