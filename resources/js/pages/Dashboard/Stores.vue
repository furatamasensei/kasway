<script setup lang="ts">
import { onMounted, ref } from "vue";
import { Head, Link } from "@inertiajs/vue3";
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
    message.value = "Store created.";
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

      <div class="grid gap-4 sm:grid-cols-2">
        <div
          v-for="store in stores"
          :key="store.public_id || store.id"
          class="rounded-xl border p-5"
          :class="String(store.public_id || store.id) === activeStoreId ? 'border-primary bg-card' : 'border-border bg-card/60'"
        >
          <div class="flex items-start justify-between gap-3">
            <div>
              <h3 class="font-semibold">{{ store.name }}</h3>
              <p class="mt-1 font-mono text-xs text-muted-foreground">{{ store.public_id || store.id }}</p>
            </div>
            <span
              v-if="String(store.public_id || store.id) === activeStoreId"
              class="rounded-full bg-primary/15 px-2.5 py-0.5 text-xs font-medium text-primary"
            >
              Active
            </span>
          </div>
          <p v-if="store.description" class="mt-3 text-sm text-muted-foreground">{{ store.description }}</p>
          <div class="mt-4 flex flex-wrap gap-2">
            <button
              type="button"
              class="rounded-lg border border-border px-3 py-1.5 text-xs hover:bg-accent"
              @click="makeDefault(String(store.public_id || store.id))"
            >
              Set Active / Default
            </button>
            <Link
              href="/dashboard/stores/setup"
              class="rounded-lg border border-border px-3 py-1.5 text-xs hover:bg-accent"
              @click="setActiveStoreId(String(store.public_id || store.id))"
            >
              Configure Setup
            </Link>
          </div>
        </div>
      </div>
    </div>
  </DashboardLayout>
</template>
