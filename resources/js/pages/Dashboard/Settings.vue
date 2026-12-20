<script setup lang="ts">
import { onMounted, ref } from "vue";
import { Head } from "@inertiajs/vue3";
import DashboardLayout from "@/layouts/DashboardLayout.vue";
import { useKaswayApi } from "@/composables/useKaswayApi";

const { currentUser, apiFetch } = useKaswayApi();
const defaultConfirmations = ref(10);
const overrides = ref<Array<{ minimum_amount: number; confirmations: number }>>([]);
const loading = ref(false);
const saving = ref(false);
const error = ref("");
const message = ref("");

async function loadPolicy() {
  loading.value = true;
  error.value = "";
  try {
    const policy = await apiFetch<any>("/confirmation-policy");
    defaultConfirmations.value = Number(policy?.default_confirmations ?? 10);
    overrides.value = Array.isArray(policy?.overrides) ? policy.overrides : [];
  } catch (err: any) {
    error.value = err?.message || "Failed to load confirmation policy.";
  } finally {
    loading.value = false;
  }
}

function addOverride() {
  overrides.value.push({ minimum_amount: 1000000000, confirmations: 100 });
}

function removeOverride(index: number) {
  overrides.value.splice(index, 1);
}

async function savePolicy() {
  saving.value = true;
  error.value = "";
  message.value = "";
  try {
    const updated = await apiFetch<any>("/confirmation-policy", {
      method: "PUT",
      body: {
        default_confirmations: Number(defaultConfirmations.value),
        overrides: overrides.value.map((o) => ({
          minimum_amount: Number(o.minimum_amount),
          confirmations: Number(o.confirmations),
        })),
      },
    });
    defaultConfirmations.value = Number(updated?.default_confirmations ?? defaultConfirmations.value);
    overrides.value = Array.isArray(updated?.overrides) ? updated.overrides : overrides.value;
    message.value = "Confirmation policy saved.";
  } catch (err: any) {
    error.value = err?.message || "Failed to save confirmation policy.";
  } finally {
    saving.value = false;
  }
}

onMounted(loadPolicy);
</script>

<template>
  <Head><title>Settings | Kasway Dashboard</title></Head>
  <DashboardLayout title="Settings">
    <div class="space-y-6 max-w-2xl">
      <div class="rounded-xl border border-border bg-card p-6">
        <h2 class="text-base font-semibold">Account</h2>
        <dl v-if="currentUser" class="mt-4 grid gap-3 sm:grid-cols-2 text-sm">
          <div>
            <dt class="text-xs text-muted-foreground">Name</dt>
            <dd class="mt-0.5 font-medium">{{ currentUser.name || "—" }}</dd>
          </div>
          <div>
            <dt class="text-xs text-muted-foreground">Email</dt>
            <dd class="mt-0.5 font-medium">{{ currentUser.email || "—" }}</dd>
          </div>
        </dl>
      </div>

      <div class="rounded-xl border border-border bg-card p-6 space-y-4">
        <div>
          <h2 class="text-base font-semibold">Confirmation Policy</h2>
          <p class="mt-1 text-sm text-muted-foreground">
            Minimum block confirmations required before a payment counts as final (10–100,000).
          </p>
        </div>

        <div v-if="loading" class="text-sm text-muted-foreground">Loading policy...</div>
        <form v-else class="space-y-4" @submit.prevent="savePolicy">
          <div>
            <label class="block text-sm font-medium mb-1.5">Default confirmations</label>
            <input
              v-model.number="defaultConfirmations"
              type="number"
              min="10"
              max="100000"
              required
              class="w-48 rounded-lg border border-border bg-background px-3.5 py-2 text-sm focus:border-primary focus:outline-none"
            />
          </div>

          <div class="space-y-2">
            <div class="flex items-center justify-between">
              <label class="text-sm font-medium">Amount overrides</label>
              <button
                type="button"
                class="rounded-lg border border-border px-2.5 py-1 text-xs hover:bg-accent"
                @click="addOverride"
              >
                + Add override
              </button>
            </div>
            <div
              v-for="(ov, idx) in overrides"
              :key="idx"
              class="flex flex-wrap items-center gap-2 rounded-lg border border-border bg-background/60 p-3"
            >
              <input
                v-model.number="ov.minimum_amount"
                type="number"
                min="0"
                required
                placeholder="Min sompi"
                class="flex-1 min-w-32 rounded-lg border border-border bg-background px-3 py-1.5 text-xs focus:border-primary focus:outline-none"
              />
              <input
                v-model.number="ov.confirmations"
                type="number"
                min="10"
                max="100000"
                required
                placeholder="Confirmations"
                class="w-32 rounded-lg border border-border bg-background px-3 py-1.5 text-xs focus:border-primary focus:outline-none"
              />
              <button
                type="button"
                class="rounded border border-border px-2.5 py-1.5 text-xs text-destructive hover:bg-accent"
                @click="removeOverride(idx)"
              >
                Remove
              </button>
            </div>
          </div>

          <button
            type="submit"
            :disabled="saving"
            class="rounded-lg bg-primary px-5 py-2 text-sm font-medium text-primary-foreground hover:opacity-90 disabled:opacity-50"
          >
            {{ saving ? "Saving..." : "Save Policy" }}
          </button>
        </form>
        <p v-if="error" class="text-sm text-destructive">{{ error }}</p>
        <p v-if="message" class="text-sm text-primary">{{ message }}</p>
      </div>
    </div>
  </DashboardLayout>
</template>
