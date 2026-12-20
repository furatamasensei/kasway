<script setup lang="ts">
import { onMounted, ref } from "vue";
import { Head, Link } from "@inertiajs/vue3";
import DashboardLayout from "@/layouts/DashboardLayout.vue";
import { useKaswayApi } from "@/composables/useKaswayApi";

const { stores, activeStoreId, setActiveStoreId, apiFetch, loadContext } = useKaswayApi();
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
    await loadContext(true);
    if (created?.id) setActiveStoreId(String(created.id));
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
      <div class="rounded-xl border border-border bg-card p-6">
        <h2 class="text-base font-semibold">Create Store</h2>
        <form class="mt-4 grid gap-4 sm:grid-cols-3" @submit.prevent="createStore">
          <input
            v-model="name"
            type="text"
            required
            placeholder="Store name"
            class="rounded-lg border border-border bg-background px-3.5 py-2 text-sm focus:border-primary focus:outline-none"
          />
          <input
            v-model="description"
            type="text"
            placeholder="Description (optional)"
            class="rounded-lg border border-border bg-background px-3.5 py-2 text-sm focus:border-primary focus:outline-none"
          />
          <button
            type="submit"
            :disabled="loading"
            class="rounded-lg bg-primary px-4 py-2 text-sm font-medium text-primary-foreground hover:opacity-90 disabled:opacity-50"
          >
            {{ loading ? "Creating..." : "Create Store" }}
          </button>
        </form>
        <p v-if="error" class="mt-3 text-sm text-destructive">{{ error }}</p>
        <p v-if="message" class="mt-3 text-sm text-primary">{{ message }}</p>
      </div>

      <div class="grid gap-4 sm:grid-cols-2">
        <div
          v-for="store in stores"
          :key="store.id"
          class="rounded-xl border p-5"
          :class="String(store.id) === activeStoreId ? 'border-primary bg-card' : 'border-border bg-card/60'"
        >
          <div class="flex items-start justify-between gap-3">
            <div>
              <h3 class="font-semibold">{{ store.name }}</h3>
              <p class="mt-1 font-mono text-xs text-muted-foreground">{{ store.id }}</p>
            </div>
            <span
              v-if="String(store.id) === activeStoreId"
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
              @click="makeDefault(String(store.id))"
            >
              Set Active / Default
            </button>
            <Link
              href="/dashboard/stores/setup"
              class="rounded-lg border border-border px-3 py-1.5 text-xs hover:bg-accent"
              @click="setActiveStoreId(String(store.id))"
            >
              Configure Setup
            </Link>
          </div>
        </div>
      </div>
    </div>
  </DashboardLayout>
</template>
