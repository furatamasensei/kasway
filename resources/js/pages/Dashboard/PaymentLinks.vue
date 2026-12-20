<script setup lang="ts">
import { ref, watch } from "vue";
import { Head } from "@inertiajs/vue3";
import DashboardLayout from "@/layouts/DashboardLayout.vue";
import { useKaswayApi } from "@/composables/useKaswayApi";

const { activeStoreId, apiFetch, extractList } = useKaswayApi();
const links = ref<Array<Record<string, any>>>([]);
const loading = ref(false);
const creating = ref(false);
const error = ref("");
const message = ref("");

const title = ref("");
const amount = ref(100000000);
const countryCode = ref("");

async function loadLinks() {
  if (!activeStoreId.value) return;
  loading.value = true;
  error.value = "";
  try {
    const res = await apiFetch<any>(`/stores/${activeStoreId.value}/payment-links`, {
      query: { per_page: 25 },
    });
    links.value = extractList(res);
  } catch (err: any) {
    error.value = err?.message || "Failed to load payment links.";
  } finally {
    loading.value = false;
  }
}

async function createLink() {
  if (!activeStoreId.value) return;
  creating.value = true;
  error.value = "";
  message.value = "";
  try {
    await apiFetch(`/stores/${activeStoreId.value}/payment-links`, {
      method: "POST",
      body: {
        title: title.value,
        amount: Number(amount.value),
        country_code: countryCode.value || undefined,
      },
    });
    title.value = "";
    countryCode.value = "";
    message.value = "Payment link created.";
    await loadLinks();
  } catch (err: any) {
    error.value = err?.message || "Failed to create payment link.";
  } finally {
    creating.value = false;
  }
}

async function toggleStatus(link: Record<string, any>) {
  if (!activeStoreId.value) return;
  error.value = "";
  message.value = "";
  const nextStatus = link.status === "active" ? "disabled" : "active";
  try {
    await apiFetch(`/stores/${activeStoreId.value}/payment-links/${link.public_id || link.id}`, {
      method: "PUT",
      body: { status: nextStatus },
    });
    message.value = `Payment link ${nextStatus}.`;
    await loadLinks();
  } catch (err: any) {
    error.value = err?.message || "Failed to update payment link.";
  }
}

watch(activeStoreId, loadLinks, { immediate: true });
</script>

<template>
  <Head><title>Payment Links | Kasway Dashboard</title></Head>
  <DashboardLayout title="Payment Links">
    <div class="space-y-6">
      <div class="rounded-xl border border-border bg-card p-6">
        <h2 class="text-base font-semibold">Create Payment Link</h2>
        <form class="mt-4 grid gap-3 sm:grid-cols-4" @submit.prevent="createLink">
          <input
            v-model="title"
            type="text"
            required
            placeholder="Link title"
            class="rounded-lg border border-border bg-background px-3 py-2 text-sm focus:border-primary focus:outline-none"
          />
          <input
            v-model.number="amount"
            type="number"
            min="1"
            required
            placeholder="Amount (sompi)"
            class="rounded-lg border border-border bg-background px-3 py-2 text-sm focus:border-primary focus:outline-none"
          />
          <input
            v-model="countryCode"
            type="text"
            maxlength="2"
            placeholder="Country (e.g. ID)"
            class="rounded-lg border border-border bg-background px-3 py-2 text-sm uppercase focus:border-primary focus:outline-none"
          />
          <button
            type="submit"
            :disabled="creating || !activeStoreId"
            class="rounded-lg bg-primary px-4 py-2 text-sm font-medium text-primary-foreground hover:opacity-90 disabled:opacity-50"
          >
            {{ creating ? "Creating..." : "Create Link" }}
          </button>
        </form>
        <p v-if="error" class="mt-3 text-sm text-destructive">{{ error }}</p>
        <p v-if="message" class="mt-3 text-sm text-primary">{{ message }}</p>
      </div>

      <div class="rounded-xl border border-border bg-card overflow-hidden">
        <div class="border-b border-border px-6 py-4">
          <h2 class="text-base font-semibold">Active & Disabled Links</h2>
        </div>
        <div v-if="loading" class="p-6 text-sm text-muted-foreground">Loading payment links...</div>
        <div v-else-if="links.length === 0" class="p-6 text-sm text-muted-foreground">No payment links yet.</div>
        <div v-else class="overflow-x-auto">
          <table class="w-full text-left text-sm">
            <thead class="border-b border-border text-xs uppercase text-muted-foreground">
              <tr>
                <th class="px-6 py-3">Title</th>
                <th class="px-6 py-3">ID</th>
                <th class="px-6 py-3">Amount (sompi)</th>
                <th class="px-6 py-3">Status</th>
                <th class="px-6 py-3 text-right">Actions</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-border">
              <tr v-for="link in links" :key="link.public_id || link.id">
                <td class="px-6 py-3 font-medium">{{ link.title }}</td>
                <td class="px-6 py-3 font-mono text-xs">{{ link.public_id || link.id }}</td>
                <td class="px-6 py-3 font-mono text-xs">{{ link.amount }}</td>
                <td class="px-6 py-3">
                  <span class="rounded-full border border-border px-2.5 py-0.5 text-xs">{{ link.status }}</span>
                </td>
                <td class="px-6 py-3 text-right">
                  <button
                    type="button"
                    class="rounded-lg border border-border px-2.5 py-1 text-xs hover:bg-accent"
                    @click="toggleStatus(link)"
                  >
                    {{ link.status === "active" ? "Disable" : "Enable" }}
                  </button>
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>
    </div>
  </DashboardLayout>
</template>
