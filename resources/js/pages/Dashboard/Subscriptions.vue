<script setup lang="ts">
import { ref, watch } from "vue";
import { Head } from "@inertiajs/vue3";
import DashboardLayout from "@/layouts/DashboardLayout.vue";
import { useKaswayApi } from "@/composables/useKaswayApi";

const { activeStoreId, apiFetch, extractList } = useKaswayApi();
const plans = ref<Array<Record<string, any>>>([]);
const customers = ref<Array<Record<string, any>>>([]);
const subscriptions = ref<Array<Record<string, any>>>([]);
const loading = ref(false);
const error = ref("");
const message = ref("");

async function loadAll() {
  if (!activeStoreId.value) return;
  loading.value = true;
  error.value = "";
  try {
    const [pRes, cRes, sRes] = await Promise.all([
      apiFetch<any>(`/stores/${activeStoreId.value}/subscription-plans`),
      apiFetch<any>(`/stores/${activeStoreId.value}/subscription-customers`),
      apiFetch<any>(`/stores/${activeStoreId.value}/subscriptions`),
    ]);
    plans.value = extractList(pRes);
    customers.value = extractList(cRes);
    subscriptions.value = extractList(sRes);
  } catch (err: any) {
    error.value = err?.message || "Failed to load subscriptions.";
  } finally {
    loading.value = false;
  }
}

async function updateStatus(id: string, status: "active" | "paused" | "cancelled") {
  if (!activeStoreId.value) return;
  error.value = "";
  message.value = "";
  try {
    await apiFetch(`/stores/${activeStoreId.value}/subscriptions/${id}`, {
      method: "PUT",
      body: { status },
    });
    message.value = `Subscription marked ${status}.`;
    await loadAll();
  } catch (err: any) {
    error.value = err?.message || "Failed to update subscription.";
  }
}

watch(activeStoreId, loadAll, { immediate: true });
</script>

<template>
  <Head><title>Subscriptions | Kasway Dashboard</title></Head>
  <DashboardLayout title="Subscriptions">
    <div class="space-y-6">
      <p v-if="error" class="text-sm text-destructive">{{ error }}</p>
      <p v-if="message" class="text-sm text-primary">{{ message }}</p>

      <div class="grid gap-4 sm:grid-cols-3">
        <div class="rounded-xl border border-border bg-card p-5">
          <p class="text-xs uppercase tracking-wider text-muted-foreground">Plans</p>
          <p class="mt-2 text-2xl font-semibold">{{ plans.length }}</p>
        </div>
        <div class="rounded-xl border border-border bg-card p-5">
          <p class="text-xs uppercase tracking-wider text-muted-foreground">Customers</p>
          <p class="mt-2 text-2xl font-semibold">{{ customers.length }}</p>
        </div>
        <div class="rounded-xl border border-border bg-card p-5">
          <p class="text-xs uppercase tracking-wider text-muted-foreground">Subscriptions</p>
          <p class="mt-2 text-2xl font-semibold">{{ subscriptions.length }}</p>
        </div>
      </div>

      <div class="rounded-xl border border-border bg-card overflow-hidden">
        <div class="border-b border-border px-6 py-4">
          <h2 class="text-base font-semibold">Active & Recent Subscriptions</h2>
        </div>
        <div v-if="loading" class="p-6 text-sm text-muted-foreground">Loading subscriptions...</div>
        <div v-else-if="subscriptions.length === 0" class="p-6 text-sm text-muted-foreground">No subscriptions yet.</div>
        <div v-else class="overflow-x-auto">
          <table class="w-full text-left text-sm">
            <thead class="border-b border-border text-xs uppercase text-muted-foreground">
              <tr>
                <th class="px-6 py-3">ID</th>
                <th class="px-6 py-3">Customer</th>
                <th class="px-6 py-3">Status</th>
                <th class="px-6 py-3 text-right">Actions</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-border">
              <tr v-for="sub in subscriptions" :key="sub.public_id || sub.id">
                <td class="px-6 py-3 font-mono text-xs">{{ sub.public_id || sub.id }}</td>
                <td class="px-6 py-3 text-xs">{{ sub.customer?.email || sub.customer?.name || "—" }}</td>
                <td class="px-6 py-3">
                  <span class="rounded-full border border-border px-2.5 py-0.5 text-xs">{{ sub.status }}</span>
                </td>
                <td class="px-6 py-3 text-right space-x-2">
                  <button
                    v-if="sub.status === 'active'"
                    type="button"
                    class="rounded border border-border px-2.5 py-1 text-xs hover:bg-accent"
                    @click="updateStatus(sub.public_id || sub.id, 'paused')"
                  >
                    Pause
                  </button>
                  <button
                    v-if="sub.status === 'paused'"
                    type="button"
                    class="rounded border border-border px-2.5 py-1 text-xs hover:bg-accent"
                    @click="updateStatus(sub.public_id || sub.id, 'active')"
                  >
                    Resume
                  </button>
                  <button
                    v-if="sub.status !== 'cancelled'"
                    type="button"
                    class="rounded border border-border px-2.5 py-1 text-xs text-destructive hover:bg-accent"
                    @click="updateStatus(sub.public_id || sub.id, 'cancelled')"
                  >
                    Cancel
                  </button>
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>

      <div class="rounded-xl border border-border bg-card overflow-hidden">
        <div class="border-b border-border px-6 py-4">
          <h2 class="text-base font-semibold">Plans</h2>
        </div>
        <div v-if="plans.length === 0" class="p-6 text-sm text-muted-foreground">No subscription plans yet.</div>
        <ul v-else class="divide-y divide-border text-sm">
          <li v-for="plan in plans" :key="plan.public_id || plan.id" class="flex items-center justify-between px-6 py-3">
            <span class="font-medium">{{ plan.name || plan.public_id }}</span>
            <span class="font-mono text-xs text-muted-foreground">{{ plan.amount }} sompi / {{ plan.interval }}</span>
          </li>
        </ul>
      </div>
    </div>
  </DashboardLayout>
</template>
