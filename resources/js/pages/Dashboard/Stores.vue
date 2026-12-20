<script setup lang="ts">
import { onMounted, ref } from "vue";
import { Head, Link, router } from "@inertiajs/vue3";
import { PlusIcon } from "lucide-vue-next";
import AppDialog from "@/components/AppDialog.vue";
import DashboardLayout from "@/layouts/DashboardLayout.vue";
import { useKaswayApi } from "@/composables/useKaswayApi";

const { stores, activeStoreId, setActiveStoreId, apiFetch, loadContext } = useKaswayApi();
const dialogOpen = ref(false);
const name = ref("");
const description = ref("");
const loading = ref(false);
const error = ref("");
const message = ref("");

async function createStore() {
  loading.value = true;
  error.value = "";
  message.value = "";
  try {
    const created = await apiFetch<any>("/stores", {
      method: "POST",
      body: { name: name.value, description: description.value || undefined },
    });
    name.value = "";
    description.value = "";
    dialogOpen.value = false;
    await loadContext(true);
    if (created?.public_id || created?.id) setActiveStoreId(String(created.public_id || created.id));
    router.visit("/dashboard/stores/setup");
  } catch (err: any) {
    error.value = err?.message || "Failed to create store.";
  } finally {
    loading.value = false;
  }
}

async function makeDefault(storeId: string) {
  error.value = "";
  message.value = "";
  try {
    await apiFetch("/default-store", { method: "PUT", body: { store_id: storeId } });
    setActiveStoreId(storeId);
    message.value = "Default store updated.";
  } catch (err: any) {
    error.value = err?.message || "Failed to set default store.";
  }
}

onMounted(() => loadContext(true));
</script>

<template>
  <Head><title>Stores | Kasway Dashboard</title></Head>
  <DashboardLayout title="Stores">
    <div class="space-y-6">
      <div class="flex flex-wrap items-center justify-between gap-3">
        <p class="text-sm text-muted-foreground">Manage your merchant stores and choose which one is active.</p>
        <button
          type="button"
          class="inline-flex items-center gap-2 rounded-full bg-primary px-4 py-2 text-sm font-medium text-primary-foreground transition hover:opacity-90"
          @click="dialogOpen = true"
        >
          <PlusIcon class="size-4" />
          <span>Create Store</span>
        </button>
      </div>

      <p v-if="error && !dialogOpen" class="text-sm text-destructive">{{ error }}</p>
      <p v-if="message" class="text-sm text-primary">{{ message }}</p>

      <AppDialog
        v-model:open="dialogOpen"
        title="Create Store"
        description="Add a new store to isolate invoices, payment links, and webhooks."
        max-width="max-w-lg"
      >
        <form class="space-y-4" @submit.prevent="createStore">
          <div>
            <label for="store-name" class="block text-xs uppercase tracking-widest text-muted-foreground mb-1.5">
              Store name
            </label>
            <input
              id="store-name"
              v-model="name"
              type="text"
              required
              placeholder="Acme Shop"
              class="w-full rounded-full border border-border bg-background px-4 py-2.5 text-sm focus:border-primary focus:outline-none"
            />
          </div>
          <div>
            <label for="store-desc" class="block text-xs uppercase tracking-widest text-muted-foreground mb-1.5">
              Description (optional)
            </label>
            <input
              id="store-desc"
              v-model="description"
              type="text"
              placeholder="Online storefront"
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
              :disabled="loading"
              class="rounded-full bg-primary px-5 py-2 text-sm font-medium text-primary-foreground hover:opacity-90 disabled:opacity-50"
            >
              {{ loading ? "Creating..." : "Create Store" }}
            </button>
          </div>
        </form>
      </AppDialog>

      <div class="rounded-xl border border-border bg-card overflow-hidden">
        <div class="border-b border-border px-6 py-4">
          <h2 class="text-base font-semibold">Your Stores</h2>
        </div>
        <div v-if="stores.length === 0" class="p-6 text-sm text-muted-foreground">No stores yet.</div>
        <div v-else class="overflow-x-auto">
          <table class="w-full text-left text-sm">
            <thead class="border-b border-border text-xs uppercase text-muted-foreground">
              <tr>
                <th class="px-6 py-3">Name</th>
                <th class="px-6 py-3">ID</th>
                <th class="px-6 py-3">Description</th>
                <th class="px-6 py-3">Status</th>
                <th class="px-6 py-3 text-right">Actions</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-border">
              <tr v-for="store in stores" :key="store.public_id || store.id">
                <td class="px-6 py-3 font-medium">{{ store.name }}</td>
                <td class="px-6 py-3 font-mono text-xs text-muted-foreground">{{ store.public_id || store.id }}</td>
                <td class="px-6 py-3 text-xs text-muted-foreground">{{ store.description || "—" }}</td>
                <td class="px-6 py-3">
                  <span
                    v-if="String(store.public_id || store.id) === activeStoreId"
                    class="rounded-full bg-primary/15 px-2.5 py-0.5 text-xs font-medium text-primary"
                  >
                    Active
                  </span>
                  <span v-else class="rounded-full border border-border px-2.5 py-0.5 text-xs text-muted-foreground">
                    {{ store.status || "inactive" }}
                  </span>
                </td>
                <td class="px-6 py-3 text-right space-x-2 whitespace-nowrap">
                  <button
                    v-if="String(store.public_id || store.id) !== activeStoreId"
                    type="button"
                    class="rounded-lg border border-border px-2.5 py-1 text-xs hover:bg-accent"
                    @click="makeDefault(String(store.public_id || store.id))"
                  >
                    Set Active
                  </button>
                  <Link
                    href="/dashboard/stores/setup"
                    class="inline-block rounded-lg border border-border px-2.5 py-1 text-xs hover:bg-accent"
                    @click="setActiveStoreId(String(store.public_id || store.id))"
                  >
                    Setup
                  </Link>
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>
    </div>
  </DashboardLayout>
</template>
