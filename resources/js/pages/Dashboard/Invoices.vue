<script setup lang="ts">
import { ref, watch } from "vue";
import { Head } from "@inertiajs/vue3";
import { PlusIcon } from "lucide-vue-next";
import AppDialog from "@/components/AppDialog.vue";
import DashboardLayout from "@/layouts/DashboardLayout.vue";
import { useKaswayApi } from "@/composables/useKaswayApi";

const { activeStoreId, apiFetch, extractList } = useKaswayApi();
const invoices = ref<Array<Record<string, any>>>([]);
const dialogOpen = ref(false);
const loading = ref(false);
const creating = ref(false);
const statusFilter = ref("");
const error = ref("");
const message = ref("");

const itemName = ref("");
const itemQty = ref(1);
const itemUnitAmount = ref(100000000);
const externalId = ref("");

async function loadInvoices() {
  if (!activeStoreId.value) return;
  loading.value = true;
  error.value = "";
  try {
    const res = await apiFetch<any>(`/stores/${activeStoreId.value}/invoices`, {
      query: { status: statusFilter.value || undefined, per_page: 25 },
    });
    invoices.value = extractList(res);
  } catch (err: any) {
    error.value = err?.message || "Failed to load invoices.";
  } finally {
    loading.value = false;
  }
}

async function createInvoice() {
  if (!activeStoreId.value) return;
  creating.value = true;
  error.value = "";
  message.value = "";
  try {
    await apiFetch(`/stores/${activeStoreId.value}/invoices`, {
      method: "POST",
      body: {
        external_id: externalId.value || undefined,
        items: [
          {
            name: itemName.value,
            quantity: Number(itemQty.value),
            unit_amount: Number(itemUnitAmount.value),
          },
        ],
      },
    });
    itemName.value = "";
    itemQty.value = 1;
    externalId.value = "";
    dialogOpen.value = false;
    message.value = "Invoice created.";
    await loadInvoices();
  } catch (err: any) {
    error.value = err?.message || "Failed to create invoice.";
  } finally {
    creating.value = false;
  }
}

async function cancelInvoice(id: string) {
  if (!activeStoreId.value) return;
  error.value = "";
  message.value = "";
  try {
    await apiFetch(`/stores/${activeStoreId.value}/invoices/${id}`, { method: "DELETE" });
    message.value = "Invoice cancelled.";
    await loadInvoices();
  } catch (err: any) {
    error.value = err?.message || "Failed to cancel invoice.";
  }
}

watch([activeStoreId, statusFilter], loadInvoices, { immediate: true });
</script>

<template>
  <Head><title>Invoices | Kasway Dashboard</title></Head>
  <DashboardLayout title="Invoices">
    <div class="space-y-6">
      <div class="flex flex-wrap items-center justify-between gap-3">
        <p class="text-sm text-muted-foreground">Issue and manage single-use KPR-1 invoices for the active store.</p>
        <button
          type="button"
          :disabled="!activeStoreId"
          class="inline-flex items-center gap-2 rounded-full bg-primary px-4 py-2 text-sm font-medium text-primary-foreground transition hover:opacity-90 disabled:opacity-50"
          @click="dialogOpen = true"
        >
          <PlusIcon class="size-4" />
          <span>Create Invoice</span>
        </button>
      </div>

      <p v-if="error && !dialogOpen" class="text-sm text-destructive">{{ error }}</p>
      <p v-if="message" class="text-sm text-primary">{{ message }}</p>

      <AppDialog
        v-model:open="dialogOpen"
        title="Create Invoice"
        description="A signed payment intent will be generated for the line item."
        max-width="max-w-lg"
      >
        <form class="space-y-4" @submit.prevent="createInvoice">
          <div>
            <label for="inv-item-name" class="block text-xs uppercase tracking-widest text-muted-foreground mb-1.5">
              Item name
            </label>
            <input
              id="inv-item-name"
              v-model="itemName"
              type="text"
              required
              placeholder="Pro Plan"
              class="w-full rounded-full border border-border bg-background px-4 py-2.5 text-sm focus:border-primary focus:outline-none"
            />
          </div>
          <div class="grid gap-4 sm:grid-cols-2">
            <div>
              <label for="inv-qty" class="block text-xs uppercase tracking-widest text-muted-foreground mb-1.5">
                Quantity
              </label>
              <input
                id="inv-qty"
                v-model.number="itemQty"
                type="number"
                min="1"
                required
                class="w-full rounded-full border border-border bg-background px-4 py-2.5 text-sm focus:border-primary focus:outline-none"
              />
            </div>
            <div>
              <label for="inv-unit" class="block text-xs uppercase tracking-widest text-muted-foreground mb-1.5">
                Unit amount (sompi)
              </label>
              <input
                id="inv-unit"
                v-model.number="itemUnitAmount"
                type="number"
                min="0"
                required
                class="w-full rounded-full border border-border bg-background px-4 py-2.5 text-sm focus:border-primary focus:outline-none"
              />
            </div>
          </div>
          <div>
            <label for="inv-ext" class="block text-xs uppercase tracking-widest text-muted-foreground mb-1.5">
              External ID (optional)
            </label>
            <input
              id="inv-ext"
              v-model="externalId"
              type="text"
              placeholder="order_12345"
              class="w-full rounded-full border border-border bg-background px-4 py-2.5 text-sm focus:border-primary focus:outline-none"
            />
          </div>
          <p v-if="error" class="text-sm text-destructive">{{ error }}</p>
          <div class="flex justify-end gap-2 pt-2">
            <button
              type="button"
              class="rounded-full border border-border px-4 py-2 text-sm hover:bg-accent"
              @click="dialogOpen = false"
            >
              Cancel
            </button>
            <button
              type="submit"
              :disabled="creating || !activeStoreId"
              class="rounded-full bg-primary px-5 py-2 text-sm font-medium text-primary-foreground hover:opacity-90 disabled:opacity-50"
            >
              {{ creating ? "Creating..." : "Create Invoice" }}
            </button>
          </div>
        </form>
      </AppDialog>

      <div class="rounded-xl border border-border bg-card overflow-hidden">
        <div class="flex flex-wrap items-center justify-between gap-3 border-b border-border px-6 py-4">
          <h2 class="text-base font-semibold">Invoices</h2>
          <select
            v-model="statusFilter"
            class="rounded-lg border border-border bg-background px-3 py-1.5 text-sm focus:border-primary focus:outline-none"
          >
            <option value="">All statuses</option>
            <option value="pending">Pending</option>
            <option value="paid">Paid</option>
            <option value="expired">Expired</option>
            <option value="cancelled">Cancelled</option>
            <option value="refunded">Refunded</option>
          </select>
        </div>

        <div v-if="loading" class="p-6 text-sm text-muted-foreground">Loading invoices...</div>
        <div v-else-if="invoices.length === 0" class="p-6 text-sm text-muted-foreground">No invoices found.</div>
        <div v-else class="overflow-x-auto">
          <table class="w-full text-left text-sm">
            <thead class="border-b border-border text-xs uppercase text-muted-foreground">
              <tr>
                <th class="px-6 py-3">ID</th>
                <th class="px-6 py-3">Status</th>
                <th class="px-6 py-3">Amount (sompi)</th>
                <th class="px-6 py-3">Created</th>
                <th class="px-6 py-3 text-right">Actions</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-border">
              <tr v-for="inv in invoices" :key="inv.public_id || inv.id">
                <td class="px-6 py-3 font-mono text-xs">{{ inv.public_id || inv.id }}</td>
                <td class="px-6 py-3">
                  <span class="rounded-full border border-border px-2.5 py-0.5 text-xs">{{ inv.status }}</span>
                </td>
                <td class="px-6 py-3 font-mono text-xs">{{ inv.total_amount ?? inv.amount ?? "—" }}</td>
                <td class="px-6 py-3 text-xs text-muted-foreground">{{ inv.created_at || "—" }}</td>
                <td class="px-6 py-3 text-right">
                  <button
                    v-if="inv.status === 'pending'"
                    type="button"
                    class="rounded-lg border border-border px-2.5 py-1 text-xs text-destructive hover:bg-accent"
                    @click="cancelInvoice(inv.public_id || inv.id)"
                  >
                    Cancel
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
