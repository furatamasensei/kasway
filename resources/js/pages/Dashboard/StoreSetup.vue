<script setup lang="ts">
import { ref, watch } from "vue";
import { Head } from "@inertiajs/vue3";
import DashboardLayout from "@/layouts/DashboardLayout.vue";
import { useKaswayApi } from "@/composables/useKaswayApi";

const { activeStoreId, apiFetch } = useKaswayApi();
const rawJson = ref("{}");
const loading = ref(false);
const saving = ref(false);
const error = ref("");
const message = ref("");

async function loadSetup() {
  if (!activeStoreId.value) return;
  loading.value = true;
  error.value = "";
  message.value = "";
  try {
    const data = await apiFetch<any>(`/stores/${activeStoreId.value}/setup`);
    rawJson.value = JSON.stringify(data, null, 2);
  } catch (err: any) {
    error.value = err?.message || "Failed to load store setup.";
  } finally {
    loading.value = false;
  }
}

async function saveSetup() {
  if (!activeStoreId.value) return;
  saving.value = true;
  error.value = "";
  message.value = "";
  try {
    const parsed = JSON.parse(rawJson.value);
    const updated = await apiFetch<any>(`/stores/${activeStoreId.value}/setup`, {
      method: "PUT",
      body: parsed,
    });
    rawJson.value = JSON.stringify(updated, null, 2);
    message.value = "Store setup saved.";
  } catch (err: any) {
    error.value = err?.message || "Invalid JSON or failed to save setup.";
  } finally {
    saving.value = false;
  }
}

watch(activeStoreId, loadSetup, { immediate: true });
</script>

<template>
  <Head><title>Store Setup | Kasway Dashboard</title></Head>
  <DashboardLayout title="Store Setup">
    <div class="rounded-xl border border-border bg-card p-6 space-y-4">
      <div>
        <h2 class="text-base font-semibold">Payout, Tax, Splits, Redirects & Webhook Setup</h2>
        <p class="mt-1 text-sm text-muted-foreground">
          Edit the store setup configuration (`PUT /api/stores/{store}/setup`). Never enter private keys here.
        </p>
      </div>
      <div v-if="loading" class="text-sm text-muted-foreground">Loading setup...</div>
      <textarea
        v-else
        v-model="rawJson"
        rows="20"
        spellcheck="false"
        class="w-full rounded-lg border border-border bg-background p-4 font-mono text-xs leading-relaxed focus:border-primary focus:outline-none"
      />
      <div class="flex items-center gap-3">
        <button
          type="button"
          :disabled="saving || !activeStoreId"
          class="rounded-lg bg-primary px-5 py-2 text-sm font-medium text-primary-foreground hover:opacity-90 disabled:opacity-50"
          @click="saveSetup"
        >
          {{ saving ? "Saving..." : "Save Setup" }}
        </button>
        <button
          type="button"
          class="rounded-lg border border-border px-4 py-2 text-sm hover:bg-accent"
          @click="loadSetup"
        >
          Reload
        </button>
      </div>
      <p v-if="error" class="text-sm text-destructive">{{ error }}</p>
      <p v-if="message" class="text-sm text-primary">{{ message }}</p>
    </div>
  </DashboardLayout>
</template>
