<script setup lang="ts">
import { ref, watch } from "vue";
import { Head, Link } from "@inertiajs/vue3";
import DashboardLayout from "@/layouts/DashboardLayout.vue";
import { useKaswayApi } from "@/composables/useKaswayApi";

const { activeStoreId, activeStore, apiFetch, extractList } = useKaswayApi();
const overview = ref<Record<string, any> | null>(null);
const invoices = ref<Array<Record<string, any>>>([]);
const loading = ref(false);
const error = ref("");

async function load() {
  if (!activeStoreId.value) return;
  loading.value = true;
  error.value = "";
  try {
    const [ov, inv] = await Promise.all([
      apiFetch<any>(`/stores/${activeStoreId.value}/overview`),
      apiFetch<any>(`/stores/${activeStoreId.value}/invoices`, { query: { per_page: 5 } }),
    ]);
    overview.value = ov;
    invoices.value = extractList(inv);
  } catch (err: any) {
    error.value = err?.message || "Failed to load overview.";
  } finally {
    loading.value = false;
  }
}

watch(activeStoreId, load, { immediate: true });
</script>

<template>
  <Head><title>Overview | Kasway Dashboard</title></Head>
  <DashboardLayout title="Overview">
    <div class="space-y-6">
      <div v-if="!activeStoreId" class="rounded-xl border border-border bg-card p-8 text-center">
        <h2 class="text-lg font-semibold">No store selected</h2>
        <p class="mt-2 text-sm text-muted-foreground">Create your first store to start accepting payments.</p>
        <Link href="/dashboard/stores" class="mt-4 inline-flex h-10 items-center rounded-lg bg-primary px-5 text-sm font-medium text-primary-foreground">
          Create Store
        </Link>
      </div>

      <template v-else>
        <div v-if="error" class="rounded-lg border border-destructive/40 bg-destructive/10 p-4 text-sm text-destructive">
          {{ error }}
        </div>

        <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
          <div class="rounded-xl border border-border bg-card p-5">
            <div class="text-xs uppercase tracking-wider text-muted-foreground">Active Store</div>
            <div class="mt-2 text-xl font-semibold truncate">{{ activeStore?.name || activeStoreId }}</div>
          </div>
          <div class="rounded-xl border border-border bg-card p-5">
            <div class="text-xs uppercase tracking-wider text-muted-foreground">Invoices</div>
            <div class="mt-2 text-2xl font-bold">{{ overview?.invoice_count ?? overview?.invoices_count ?? invoices.length }}</div>
          </div>
          <div class="rounded-xl border border-border bg-card p-5">
            <div class="text-xs uppercase tracking-wider text-muted-foreground">Paid Invoices</div>
            <div class="mt-2 text-2xl font-bold text-primary">{{ overview?.paid_invoice_count ?? overview?.paid_count ?? 0 }}</div>
          </div>
          <div class="rounded-xl border border-border bg-card p-5">
            <div class="text-xs uppercase tracking-wider text-muted-foreground">Open Invoices</div>
            <div class="mt-2 text-2xl font-bold">{{ overview?.open_invoice_count ?? overview?.open_count ?? 0 }}</div>
          </div>
        </div>

        <div class="rounded-xl border border-border bg-card">
          <div class="flex items-center justify-between border-b border-border px-5 py-4">
            <h2 class="font-semibold">Recent Invoices</h2>
            <Link href="/dashboard/invoices" class="text-sm text-primary hover:underline">View all</Link>
          </div>
          <div v-if="loading" class="p-6 text-sm text-muted-foreground">Loading...</div>
          <div v-else-if="invoices.length === 0" class="p-6 text-sm text-muted-foreground">
            No invoices yet for this store.
          </div>
          <div v-else class="overflow-x-auto">
            <table class="w-full text-sm">
              <thead class="border-b border-border text-left text-xs uppercase text-muted-foreground">
                <tr>
                  <th class="px-5 py-3">ID</th>
                  <th class="px-5 py-3">Status</th>
                  <th class="px-5 py-3">Amount</th>
                  <th class="px-5 py-3">Created</th>
                </tr>
              </thead>
              <tbody class="divide-y divide-border">
                <tr v-for="inv in invoices" :key="inv.id">
                  <td class="px-5 py-3 font-mono text-xs">{{ inv.id }}</td>
                  <td class="px-5 py-3">
                    <span class="rounded-full border border-border px-2.5 py-0.5 text-xs capitalize">{{ inv.status }}</span>
                  </td>
                  <td class="px-5 py-3">{{ inv.total_amount ?? inv.amount ?? "-" }} {{ inv.currency ?? "" }}</td>
                  <td class="px-5 py-3 text-muted-foreground">{{ inv.created_at ?? "-" }}</td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>
      </template>
    </div>
  </DashboardLayout>
</template>
