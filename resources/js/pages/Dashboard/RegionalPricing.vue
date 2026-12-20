<script setup lang="ts">
import { ref, watch } from "vue";
import { Head } from "@inertiajs/vue3";
import DashboardLayout from "@/layouts/DashboardLayout.vue";
import { useKaswayApi } from "@/composables/useKaswayApi";

const { activeStoreId, apiFetch } = useKaswayApi();
const fallbackPolicy = ref("fail_closed");
const sellableCountriesText = ref("");
const loading = ref(false);
const saving = ref(false);
const error = ref("");
const message = ref("");

async function loadPricing() {
  if (!activeStoreId.value) return;
  loading.value = true;
  error.value = "";
  message.value = "";
  try {
    const data = await apiFetch<any>(`/stores/${activeStoreId.value}/regional-pricing`);
    fallbackPolicy.value = data?.fallback_policy || "fail_closed";
    sellableCountriesText.value = Array.isArray(data?.sellable_countries)
      ? data.sellable_countries.join(", ")
      : "";
  } catch (err: any) {
    error.value = err?.message || "Failed to load regional pricing.";
  } finally {
    loading.value = false;
  }
}

async function savePricing() {
  if (!activeStoreId.value) return;
  saving.value = true;
  error.value = "";
  message.value = "";
  try {
    const sellable_countries = sellableCountriesText.value
      .split(/[\s,]+/)
      .map((c) => c.trim().toUpperCase())
      .filter(Boolean);
    const updated = await apiFetch<any>(`/stores/${activeStoreId.value}/regional-pricing`, {
      method: "PUT",
      body: {
        fallback_policy: fallbackPolicy.value,
        sellable_countries,
      },
    });
    fallbackPolicy.value = updated?.fallback_policy || fallbackPolicy.value;
    sellableCountriesText.value = Array.isArray(updated?.sellable_countries)
      ? updated.sellable_countries.join(", ")
      : sellableCountriesText.value;
    message.value = "Regional pricing saved.";
  } catch (err: any) {
    error.value = err?.message || "Failed to save regional pricing.";
  } finally {
    saving.value = false;
  }
}

watch(activeStoreId, loadPricing, { immediate: true });
</script>

<template>
  <Head><title>Regional Pricing | Kasway Dashboard</title></Head>
  <DashboardLayout title="Regional Pricing">
    <div class="rounded-xl border border-border bg-card p-6 space-y-5 max-w-2xl">
      <div>
        <h2 class="text-base font-semibold">Country Availability & Fallback Policy</h2>
        <p class="mt-1 text-sm text-muted-foreground">
          Configure where this store sells and how buyers outside listed countries are handled.
        </p>
      </div>

      <div v-if="loading" class="text-sm text-muted-foreground">Loading settings...</div>
      <form v-else class="space-y-4" @submit.prevent="savePricing">
        <div>
          <label class="block text-sm font-medium mb-1.5">Fallback policy</label>
          <select
            v-model="fallbackPolicy"
            class="w-full rounded-lg border border-border bg-background px-3.5 py-2 text-sm focus:border-primary focus:outline-none"
          >
            <option value="fail_closed">Fail closed (block unlisted countries)</option>
            <option value="allow_default_price">Allow default price</option>
          </select>
        </div>
        <div>
          <label class="block text-sm font-medium mb-1.5">Sellable countries (ISO-2 codes, comma-separated)</label>
          <textarea
            v-model="sellableCountriesText"
            rows="4"
            placeholder="US, ID, SG, JP"
            class="w-full rounded-lg border border-border bg-background p-3 font-mono text-sm uppercase focus:border-primary focus:outline-none"
          />
        </div>
        <button
          type="submit"
          :disabled="saving || !activeStoreId"
          class="rounded-lg bg-primary px-5 py-2 text-sm font-medium text-primary-foreground hover:opacity-90 disabled:opacity-50"
        >
          {{ saving ? "Saving..." : "Save Regional Pricing" }}
        </button>
      </form>
      <p v-if="error" class="text-sm text-destructive">{{ error }}</p>
      <p v-if="message" class="text-sm text-primary">{{ message }}</p>
    </div>
  </DashboardLayout>
</template>
