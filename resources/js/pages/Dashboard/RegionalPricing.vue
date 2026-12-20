<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { Head } from "@inertiajs/vue3";
import DashboardLayout from "@/layouts/DashboardLayout.vue";
import { useKaswayApi } from "@/composables/useKaswayApi";

interface CountryOption {
  code: string;
  name: string;
}

const fallbackOptions = [
  {
    value: "fail_closed",
    title: "Fail closed",
    subtitle: "Block checkout for buyers outside your selected countries.",
  },
  {
    value: "allow_default_price",
    title: "Allow default price",
    subtitle: "Fall back to the store's default price for unlisted countries.",
  },
];

const { activeStoreId, apiFetch } = useKaswayApi();
const fallbackPolicy = ref("fail_closed");
const countries = ref<CountryOption[]>([]);
const selectedCodes = ref<string[]>([]);
const searchQuery = ref("");
const loading = ref(false);
const saving = ref(false);
const error = ref("");
const message = ref("");

const filteredCountries = computed(() => {
  const q = searchQuery.value.trim().toLowerCase();
  if (!q) return countries.value;
  return countries.value.filter(
    (c) => c.name.toLowerCase().includes(q) || c.code.toLowerCase().includes(q),
  );
});

function selectAll() {
  selectedCodes.value = countries.value.map((c) => c.code);
}

function clearAll() {
  selectedCodes.value = [];
}

async function loadPricing() {
  if (!activeStoreId.value) return;
  loading.value = true;
  error.value = "";
  message.value = "";
  try {
    const [pricingData, countryList] = await Promise.all([
      apiFetch<any>(`/stores/${activeStoreId.value}/regional-pricing`),
      apiFetch<CountryOption[]>("/countries"),
    ]);
    fallbackPolicy.value = pricingData?.fallback_policy || "fail_closed";
    selectedCodes.value = Array.isArray(pricingData?.sellable_countries)
      ? pricingData.sellable_countries.map((c: string) => c.toUpperCase())
      : [];
    countries.value = Array.isArray(countryList) ? countryList : [];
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
    const updated = await apiFetch<any>(`/stores/${activeStoreId.value}/regional-pricing`, {
      method: "PUT",
      body: {
        fallback_policy: fallbackPolicy.value,
        sellable_countries: selectedCodes.value,
      },
    });
    fallbackPolicy.value = updated?.fallback_policy || fallbackPolicy.value;
    selectedCodes.value = Array.isArray(updated?.sellable_countries)
      ? updated.sellable_countries.map((c: string) => c.toUpperCase())
      : selectedCodes.value;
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
    <div v-if="loading" class="text-sm text-muted-foreground">Loading regional pricing...</div>
    <form v-else class="space-y-6 max-w-3xl" @submit.prevent="savePricing">
      <!-- Fallback Policy -->
      <section class="border border-border bg-card p-6 space-y-4">
        <div>
          <h2 class="text-base font-semibold">Fallback Policy</h2>
          <p class="mt-1 text-xs text-muted-foreground">
            Choose what happens when a buyer checks out from a country not selected below.
          </p>
        </div>

        <div class="grid gap-3 sm:grid-cols-2">
          <label
            v-for="opt in fallbackOptions"
            :key="opt.value"
            class="flex cursor-pointer items-start gap-3 border px-4 py-3.5 transition-colors"
            :class="
              fallbackPolicy === opt.value
                ? 'border-primary/60 bg-primary/10'
                : 'border-border bg-background/60 hover:bg-accent/40'
            "
          >
            <input
              v-model="fallbackPolicy"
              type="radio"
              name="fallback_policy"
              :value="opt.value"
              class="mt-0.5 accent-primary shrink-0"
            />
            <span class="min-w-0 space-y-0.5">
              <span class="block text-sm font-medium text-foreground">{{ opt.title }}</span>
              <span class="block text-xs text-muted-foreground leading-relaxed">{{ opt.subtitle }}</span>
            </span>
          </label>
        </div>
      </section>

      <!-- Sellable Countries -->
      <section class="border border-border bg-card p-6 space-y-4">
        <div class="flex flex-wrap items-start justify-between gap-3">
          <div>
            <h2 class="text-base font-semibold">Sellable Countries</h2>
            <p class="mt-1 text-xs text-muted-foreground">
              Select the countries where this store accepts orders ({{ selectedCodes.length }} of {{ countries.length }} selected).
            </p>
          </div>
          <div class="flex items-center gap-2">
            <button
              type="button"
              class="rounded-full border border-border px-3 py-1 text-xs hover:bg-accent"
              @click="selectAll"
            >
              Select all
            </button>
            <button
              type="button"
              class="rounded-full border border-border px-3 py-1 text-xs hover:bg-accent"
              @click="clearAll"
            >
              Clear
            </button>
          </div>
        </div>

        <input
          v-model="searchQuery"
          type="search"
          placeholder="Search country by name or code..."
          class="w-full rounded-full border border-border bg-background px-4 py-2 text-sm focus:border-primary focus:outline-none"
        />

        <div v-if="filteredCountries.length === 0" class="py-6 text-center text-sm text-muted-foreground">
          No matching countries found.
        </div>
        <div v-else class="grid gap-2.5 sm:grid-cols-2 md:grid-cols-3">
          <label
            v-for="country in filteredCountries"
            :key="country.code"
            class="flex cursor-pointer items-center gap-3 border px-3.5 py-2.5 transition-colors"
            :class="
              selectedCodes.includes(country.code)
                ? 'border-primary/60 bg-primary/10'
                : 'border-border bg-background/60 hover:bg-accent/40'
            "
          >
            <input
              v-model="selectedCodes"
              type="checkbox"
              :value="country.code"
              class="accent-primary shrink-0"
            />
            <span class="min-w-0 flex-1 truncate">
              <span class="block truncate text-sm font-medium text-foreground">{{ country.name }}</span>
              <span class="block font-mono text-[11px] text-muted-foreground">{{ country.code }}</span>
            </span>
          </label>
        </div>
      </section>

      <div class="flex items-center gap-3">
        <button
          type="submit"
          :disabled="saving || !activeStoreId"
          class="rounded-full bg-primary px-6 py-2.5 text-sm font-medium text-primary-foreground transition hover:opacity-90 disabled:opacity-50"
        >
          {{ saving ? "Saving..." : "Save Regional Pricing" }}
        </button>
      </div>

      <p v-if="error" class="text-sm text-destructive">{{ error }}</p>
      <p v-if="message" class="text-sm text-primary">{{ message }}</p>
    </form>
  </DashboardLayout>
</template>
