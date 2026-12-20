<script setup lang="ts">
import { ref, watch } from "vue";
import { Head } from "@inertiajs/vue3";
import { PlusIcon } from "lucide-vue-next";
import AppDialog from "@/components/AppDialog.vue";
import DashboardLayout from "@/layouts/DashboardLayout.vue";
import { useKaswayApi } from "@/composables/useKaswayApi";

const { activeStoreId, apiFetch, extractList } = useKaswayApi();
const links = ref<Array<Record<string, any>>>([]);
const dialogOpen = ref(false);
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
    dialogOpen.value = false;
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
      <div class="flex flex-wrap items-center justify-between gap-3">
        <p class="text-sm text-muted-foreground">Create shareable payment links for fixed-price checkouts.</p>
        <button
          type="button"
          :disabled="!activeStoreId"
          class="inline-flex items-center gap-2 rounded-full bg-primary px-4 py-2 text-sm font-medium text-primary-foreground transition hover:opacity-90 disabled:opacity-50"
          @click="dialogOpen = true"
        >
          <PlusIcon class="size-4" />
          <span>Create Link</span>
        </button>
      </div>

      <p v-if="error && !dialogOpen" class="text-sm text-destructive">{{ error }}</p>
      <p v-if="message" class="text-sm text-primary">{{ message }}</p>

      <AppDialog
        v-model:open="dialogOpen"
        title="Create Payment Link"
        description="Customers can open this link to generate an invoice and pay."
        max-width="max-w-lg"
      >
        <form class="space-y-4" @submit.prevent="createLink">
          <div>
            <label for="link-title" class="block text-xs uppercase tracking-widest text-muted-foreground mb-1.5">
              Title
            </label>
            <input
              id="link-title"
              v-model="title"
              type="text"
              required
              placeholder="Coffee Mug"
              class="w-full rounded-full border border-border bg-background px-4 py-2.5 text-sm focus:border-primary focus:outline-none"
            />
          </div>
          <div class="grid gap-4 sm:grid-cols-2">
            <div>
              <label for="link-amount" class="block text-xs uppercase tracking-widest text-muted-foreground mb-1.5">
                Amount (sompi)
              </label>
              <input
                id="link-amount"
                v-model.number="amount"
                type="number"
                min="1"
                required
                class="w-full rounded-full border border-border bg-background px-4 py-2.5 text-sm focus:border-primary focus:outline-none"
              />
            </div>
            <div>
              <label for="link-country" class="block text-xs uppercase tracking-widest text-muted-foreground mb-1.5">
                Country (optional)
              </label>
              <input
                id="link-country"
                v-model="countryCode"
                type="text"
                maxlength="2"
                placeholder="ID"
                class="w-full rounded-full border border-border bg-background px-4 py-2.5 text-sm uppercase focus:border-primary focus:outline-none"
              />
            </div>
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
              {{ creating ? "Creating..." : "Create Link" }}
            </button>
          </div>
        </form>
      </AppDialog>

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
