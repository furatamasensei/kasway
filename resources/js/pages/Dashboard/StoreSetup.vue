<script setup lang="ts">
import { ref, watch } from "vue";
import { Head, router } from "@inertiajs/vue3";
import { PlusIcon, Trash2Icon } from "lucide-vue-next";
import DashboardLayout from "@/layouts/DashboardLayout.vue";
import { ApiClientError, useKaswayApi } from "@/composables/useKaswayApi";

interface SplitItem {
  identifier: string;
  address: string;
  percentage: number;
}

const { activeStoreId, stores, setActiveStoreId, loadContext, apiFetch } = useKaswayApi();

const newStoreName = ref("");
const newStoreDescription = ref("");
const creatingStore = ref(false);

const mainAddress = ref("");
const taxEnabled = ref(false);
const taxAddress = ref("");
const taxPercentage = ref<number | "">("");
const splitEnabled = ref(false);
const splits = ref<SplitItem[]>([]);
const redirectUrl = ref("");
const webhookUrl = ref("");
const configCommitment = ref<string | null>(null);

const loading = ref(false);
const saving = ref(false);
const notConfiguredYet = ref(false);
const error = ref("");
const message = ref("");

function applySetup(data: any) {
  mainAddress.value = data?.main_address ?? "";
  taxEnabled.value = Boolean(data?.tax_enabled);
  taxAddress.value = data?.tax_address ?? "";
  taxPercentage.value = data?.tax_percentage ?? "";
  splitEnabled.value = Boolean(data?.split_enabled);
  splits.value = Array.isArray(data?.splits)
    ? data.splits.map((s: any) => ({
        identifier: s?.identifier ?? "",
        address: s?.address ?? "",
        percentage: Number(s?.percentage ?? 0),
      }))
    : [];
  redirectUrl.value = data?.redirect_url ?? "";
  webhookUrl.value = data?.webhook_url ?? "";
  configCommitment.value = data?.config_commitment ?? null;
}

function addSplit() {
  if (splits.value.length >= 5) return;
  splits.value.push({ identifier: "", address: "", percentage: 10 });
}

function removeSplit(index: number) {
  splits.value.splice(index, 1);
}

async function createFirstStore() {
  creatingStore.value = true;
  error.value = "";
  message.value = "";
  try {
    const created = await apiFetch<any>("/stores", {
      method: "POST",
      body: {
        name: newStoreName.value.trim(),
        description: newStoreDescription.value.trim() || undefined,
      },
    });
    newStoreName.value = "";
    newStoreDescription.value = "";
    await loadContext(true);
    if (created?.public_id || created?.id) {
      setActiveStoreId(String(created.public_id || created.id));
    }
    notConfiguredYet.value = true;
  } catch (err: any) {
    error.value = err?.message || "Failed to create store.";
  } finally {
    creatingStore.value = false;
  }
}

async function loadSetup() {
  if (!activeStoreId.value) return;
  loading.value = true;
  notConfiguredYet.value = false;
  error.value = "";
  message.value = "";
  try {
    const data = await apiFetch<any>(`/stores/${activeStoreId.value}/setup`);
    applySetup(data);
  } catch (err: any) {
    if (err instanceof ApiClientError && err.status === 404) {
      applySetup({});
      notConfiguredYet.value = true;
    } else {
      error.value = err?.message || "Failed to load store setup.";
    }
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
    const payload = {
      main_address: mainAddress.value.trim(),
      tax_enabled: taxEnabled.value,
      tax_address: taxEnabled.value && taxAddress.value.trim() ? taxAddress.value.trim() : null,
      tax_percentage:
        taxEnabled.value && taxPercentage.value !== "" ? Number(taxPercentage.value) : null,
      split_enabled: splitEnabled.value,
      splits: splitEnabled.value
        ? splits.value.map((s) => ({
            identifier: s.identifier.trim(),
            address: s.address.trim(),
            percentage: Number(s.percentage),
          }))
        : [],
      redirect_url: redirectUrl.value.trim() || null,
      webhook_url: webhookUrl.value.trim() || null,
    };

    const updated = await apiFetch<any>(`/stores/${activeStoreId.value}/setup`, {
      method: "PUT",
      body: payload,
    });
    applySetup(updated);
    notConfiguredYet.value = false;
    message.value = "Store setup saved. Redirecting to dashboard...";
    setTimeout(() => router.visit("/dashboard"), 500);
  } catch (err: any) {
    error.value = err?.message || "Failed to save store setup.";
  } finally {
    saving.value = false;
  }
}

watch(activeStoreId, loadSetup, { immediate: true });
</script>

<template>
  <Head><title>Store Onboarding | Kasway Dashboard</title></Head>
  <DashboardLayout title="Store Onboarding">
    <!-- Step 1: User has no store yet -->
    <form
      v-if="stores.length === 0"
      class="space-y-6 max-w-xl border border-border bg-card p-6"
      @submit.prevent="createFirstStore"
    >
      <div>
        <p class="text-[10px] uppercase tracking-widest text-primary">Step 1 of 2 — Onboarding</p>
        <h2 class="mt-1 text-lg font-semibold">Create your first store</h2>
        <p class="mt-1 text-xs text-muted-foreground">
          Complete store onboarding before accessing the dashboard.
        </p>
      </div>
      <div>
        <label for="onboard-store-name" class="block text-xs uppercase tracking-widest text-muted-foreground mb-1.5">
          Store name
        </label>
        <input
          id="onboard-store-name"
          v-model="newStoreName"
          type="text"
          required
          placeholder="Acme Shop"
          class="w-full rounded-full border border-border bg-background px-4 py-2.5 text-sm focus:border-primary focus:outline-none"
        />
      </div>
      <div>
        <label for="onboard-store-desc" class="block text-xs uppercase tracking-widest text-muted-foreground mb-1.5">
          Description (optional)
        </label>
        <input
          id="onboard-store-desc"
          v-model="newStoreDescription"
          type="text"
          placeholder="Online storefront"
          class="w-full rounded-full border border-border bg-background px-4 py-2.5 text-sm focus:border-primary focus:outline-none"
        />
      </div>
      <p v-if="error" class="text-sm text-destructive">{{ error }}</p>
      <button
        type="submit"
        :disabled="creatingStore"
        class="rounded-full bg-primary px-6 py-2.5 text-sm font-medium text-primary-foreground transition hover:opacity-90 disabled:opacity-50"
      >
        {{ creatingStore ? "Creating..." : "Continue to Payout Setup" }}
      </button>
    </form>

    <div v-else-if="loading" class="text-sm text-muted-foreground">Loading setup...</div>
    <form v-else class="space-y-6 max-w-3xl" @submit.prevent="saveSetup">
      <div class="border border-primary/40 bg-primary/10 px-4 py-3 text-sm text-primary">
        <span class="block text-[10px] uppercase tracking-widest mb-0.5">Step 2 of 2 — Mandatory Onboarding</span>
        Configure your payout address for this store to continue to the dashboard.
      </div>

      <!-- Payout Address -->
      <section class="border border-border bg-card p-6 space-y-4">
        <div>
          <h2 class="text-base font-semibold">Payout Address</h2>
          <p class="mt-1 text-xs text-muted-foreground">
            Primary Kaspa wallet address that receives settled payments. Never enter a private key or seed phrase.
          </p>
        </div>
        <div>
          <label for="setup-main-address" class="block text-xs uppercase tracking-widest text-muted-foreground mb-1.5">
            Main Kaspa address
          </label>
          <input
            id="setup-main-address"
            v-model="mainAddress"
            type="text"
            required
            placeholder="kaspa:... or kaspatest:..."
            class="w-full rounded-full border border-border bg-background px-4 py-2.5 font-mono text-sm focus:border-primary focus:outline-none"
          />
        </div>
      </section>

      <!-- Tax -->
      <section class="border border-border bg-card p-6 space-y-4">
        <div class="flex items-start justify-between gap-4">
          <div>
            <h2 class="text-base font-semibold">Tax Output</h2>
            <p class="mt-1 text-xs text-muted-foreground">
              Automatically route a percentage of each payment to a separate tax wallet.
            </p>
          </div>
          <label class="flex cursor-pointer items-center gap-2 text-sm">
            <input v-model="taxEnabled" type="checkbox" class="accent-primary" />
            <span>Enable tax</span>
          </label>
        </div>

        <div v-if="taxEnabled" class="grid gap-4 sm:grid-cols-3 pt-2 border-t border-border">
          <div class="sm:col-span-2">
            <label for="setup-tax-address" class="block text-xs uppercase tracking-widest text-muted-foreground mb-1.5">
              Tax Kaspa address
            </label>
            <input
              id="setup-tax-address"
              v-model="taxAddress"
              type="text"
              required
              placeholder="kaspa:... or kaspatest:..."
              class="w-full rounded-full border border-border bg-background px-4 py-2.5 font-mono text-sm focus:border-primary focus:outline-none"
            />
          </div>
          <div>
            <label for="setup-tax-pct" class="block text-xs uppercase tracking-widest text-muted-foreground mb-1.5">
              Percentage (%)
            </label>
            <input
              id="setup-tax-pct"
              v-model="taxPercentage"
              type="number"
              min="0"
              max="100"
              step="0.01"
              required
              placeholder="10"
              class="w-full rounded-full border border-border bg-background px-4 py-2.5 text-sm focus:border-primary focus:outline-none"
            />
          </div>
        </div>
      </section>

      <!-- Revenue Splits -->
      <section class="border border-border bg-card p-6 space-y-4">
        <div class="flex items-start justify-between gap-4">
          <div>
            <h2 class="text-base font-semibold">Revenue Splits</h2>
            <p class="mt-1 text-xs text-muted-foreground">
              Split payouts across up to 5 partner or affiliate Kaspa addresses directly inside the covenant.
            </p>
          </div>
          <label class="flex cursor-pointer items-center gap-2 text-sm">
            <input v-model="splitEnabled" type="checkbox" class="accent-primary" />
            <span>Enable splits</span>
          </label>
        </div>

        <div v-if="splitEnabled" class="space-y-3 pt-2 border-t border-border">
          <div
            v-for="(split, idx) in splits"
            :key="idx"
            class="grid gap-3 border border-border bg-background/60 p-4 sm:grid-cols-12 sm:items-end"
          >
            <div class="sm:col-span-3">
              <label :for="`split-id-${idx}`" class="block text-[10px] uppercase tracking-widest text-muted-foreground mb-1">
                Label
              </label>
              <input
                :id="`split-id-${idx}`"
                v-model="split.identifier"
                type="text"
                required
                placeholder="partner_a"
                class="w-full rounded-full border border-border bg-background px-3.5 py-2 text-sm focus:border-primary focus:outline-none"
              />
            </div>
            <div class="sm:col-span-6">
              <label :for="`split-addr-${idx}`" class="block text-[10px] uppercase tracking-widest text-muted-foreground mb-1">
                Kaspa address
              </label>
              <input
                :id="`split-addr-${idx}`"
                v-model="split.address"
                type="text"
                required
                placeholder="kaspa:... or kaspatest:..."
                class="w-full rounded-full border border-border bg-background px-3.5 py-2 font-mono text-xs focus:border-primary focus:outline-none"
              />
            </div>
            <div class="sm:col-span-2">
              <label :for="`split-pct-${idx}`" class="block text-[10px] uppercase tracking-widest text-muted-foreground mb-1">
                Share (%)
              </label>
              <input
                :id="`split-pct-${idx}`"
                v-model.number="split.percentage"
                type="number"
                min="0.01"
                max="100"
                step="0.01"
                required
                class="w-full rounded-full border border-border bg-background px-3.5 py-2 text-sm focus:border-primary focus:outline-none"
              />
            </div>
            <div class="sm:col-span-1 flex justify-end">
              <button
                type="button"
                class="inline-flex size-9 items-center justify-center rounded-full border border-border text-destructive hover:bg-accent"
                aria-label="Remove split"
                @click="removeSplit(idx)"
              >
                <Trash2Icon class="size-4" />
              </button>
            </div>
          </div>

          <button
            v-if="splits.length < 5"
            type="button"
            class="inline-flex items-center gap-2 rounded-full border border-border px-4 py-2 text-xs hover:bg-accent"
            @click="addSplit"
          >
            <PlusIcon class="size-3.5" />
            <span>Add split ({{ splits.length }}/5)</span>
          </button>
        </div>
      </section>

      <!-- Redirect & Webhook URLs -->
      <section class="border border-border bg-card p-6 space-y-4">
        <div>
          <h2 class="text-base font-semibold">Redirects & Default Webhook</h2>
          <p class="mt-1 text-xs text-muted-foreground">
            Optional HTTPS URLs used after checkout completes.
          </p>
        </div>
        <div class="grid gap-4 sm:grid-cols-2">
          <div>
            <label for="setup-redirect-url" class="block text-xs uppercase tracking-widest text-muted-foreground mb-1.5">
              Redirect URL (optional)
            </label>
            <input
              id="setup-redirect-url"
              v-model="redirectUrl"
              type="url"
              placeholder="https://example.com/thank-you"
              class="w-full rounded-full border border-border bg-background px-4 py-2.5 text-sm focus:border-primary focus:outline-none"
            />
          </div>
          <div>
            <label for="setup-webhook-url" class="block text-xs uppercase tracking-widest text-muted-foreground mb-1.5">
              Webhook URL (optional)
            </label>
            <input
              id="setup-webhook-url"
              v-model="webhookUrl"
              type="url"
              placeholder="https://example.com/webhooks/kasway"
              class="w-full rounded-full border border-border bg-background px-4 py-2.5 text-sm focus:border-primary focus:outline-none"
            />
          </div>
        </div>
      </section>

      <!-- Commitment hash -->
      <section v-if="configCommitment" class="border border-border bg-background/60 px-5 py-3 flex items-center justify-between gap-4">
        <span class="text-xs uppercase tracking-widest text-muted-foreground">Config commitment</span>
        <code class="truncate font-mono text-xs text-primary">{{ configCommitment }}</code>
      </section>

      <div class="flex flex-wrap items-center gap-3">
        <button
          type="submit"
          :disabled="saving || !activeStoreId"
          class="rounded-full bg-primary px-6 py-2.5 text-sm font-medium text-primary-foreground transition hover:opacity-90 disabled:opacity-50"
        >
          {{ saving ? "Saving..." : "Save Setup" }}
        </button>
        <button
          type="button"
          class="rounded-full border border-border px-5 py-2.5 text-sm hover:bg-accent"
          @click="loadSetup"
        >
          Reload
        </button>
      </div>

      <p v-if="error" class="text-sm text-destructive">{{ error }}</p>
      <p v-if="message" class="text-sm text-primary">{{ message }}</p>
    </form>
  </DashboardLayout>
</template>
