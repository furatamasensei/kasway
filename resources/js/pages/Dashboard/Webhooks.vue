<script setup lang="ts">
import { ref, watch } from "vue";
import { Head } from "@inertiajs/vue3";
import { PlusIcon } from "lucide-vue-next";
import AppDialog from "@/components/AppDialog.vue";
import DashboardLayout from "@/layouts/DashboardLayout.vue";
import { useKaswayApi } from "@/composables/useKaswayApi";

const { activeStoreId, apiFetch, extractList } = useKaswayApi();
const endpoints = ref<Array<Record<string, any>>>([]);
const events = ref<Array<Record<string, any>>>([]);
const deliveries = ref<Array<Record<string, any>>>([]);
const dialogOpen = ref(false);
const loading = ref(false);
const creating = ref(false);
const error = ref("");
const message = ref("");
const revealedSecret = ref("");

const allEvents = [
  "invoice.created",
  "invoice.cancelled",
  "invoice.expired",
  "payment.confirmed",
  "invoice.paid",
  "invoice.refunded",
  "subscription.created",
  "subscription.paused",
  "subscription.resumed",
  "subscription.cancelled",
  "subscription.invoice.created",
  "subscription.invoice.paid",
  "subscription.price.changed",
  "subscription.past_due",
];

const url = ref("");
const selectedEvents = ref<string[]>(["payment.confirmed", "invoice.paid", "invoice.expired"]);

async function loadAll() {
  if (!activeStoreId.value) return;
  loading.value = true;
  error.value = "";
  try {
    const [epRes, evRes, delRes] = await Promise.all([
      apiFetch<any>(`/stores/${activeStoreId.value}/webhook-endpoints`),
      apiFetch<any>(`/stores/${activeStoreId.value}/webhook-events`),
      apiFetch<any>(`/stores/${activeStoreId.value}/webhook-deliveries`),
    ]);
    endpoints.value = extractList(epRes);
    events.value = extractList(evRes);
    deliveries.value = extractList(delRes);
  } catch (err: any) {
    error.value = err?.message || "Failed to load webhooks.";
  } finally {
    loading.value = false;
  }
}

async function createEndpoint() {
  if (!activeStoreId.value) return;
  creating.value = true;
  error.value = "";
  message.value = "";
  revealedSecret.value = "";
  try {
    const res = await apiFetch<any>(`/stores/${activeStoreId.value}/webhook-endpoints`, {
      method: "POST",
      body: { url: url.value, events: selectedEvents.value },
    });
    revealedSecret.value = res?.secret || "";
    url.value = "";
    dialogOpen.value = false;
    message.value = "Webhook endpoint created. Copy the signing secret now.";
    await loadAll();
  } catch (err: any) {
    error.value = err?.message || "Failed to create webhook endpoint.";
  } finally {
    creating.value = false;
  }
}

async function rotateSecret(id: string) {
  if (!activeStoreId.value) return;
  error.value = "";
  revealedSecret.value = "";
  try {
    const res = await apiFetch<any>(`/stores/${activeStoreId.value}/webhook-endpoints/${id}/secret`, {
      method: "POST",
    });
    revealedSecret.value = res?.secret || "";
    message.value = "Webhook secret rotated.";
  } catch (err: any) {
    error.value = err?.message || "Failed to rotate secret.";
  }
}

async function sendTestEvent(id: string) {
  if (!activeStoreId.value) return;
  error.value = "";
  message.value = "";
  try {
    await apiFetch(`/stores/${activeStoreId.value}/webhook-endpoints/${id}/test-events`, {
      method: "POST",
    });
    message.value = "Test event queued.";
    await loadAll();
  } catch (err: any) {
    error.value = err?.message || "Failed to send test event.";
  }
}

async function replayDelivery(id: string) {
  if (!activeStoreId.value) return;
  error.value = "";
  message.value = "";
  try {
    await apiFetch(`/stores/${activeStoreId.value}/webhook-deliveries/${id}/replays`, {
      method: "POST",
    });
    message.value = "Delivery replay queued.";
    await loadAll();
  } catch (err: any) {
    error.value = err?.message || "Failed to replay delivery.";
  }
}

watch(activeStoreId, loadAll, { immediate: true });
</script>

<template>
  <Head><title>Webhooks | Kasway Dashboard</title></Head>
  <DashboardLayout title="Webhooks">
    <div class="space-y-6">
      <div v-if="revealedSecret" class="rounded-xl border border-primary/50 bg-primary/10 p-5 space-y-2">
        <p class="text-sm font-semibold text-primary">Save this webhook signing secret</p>
        <code class="block overflow-x-auto rounded-lg border border-border bg-background px-3 py-2 text-xs">
          {{ revealedSecret }}
        </code>
      </div>

      <div class="flex flex-wrap items-center justify-between gap-3">
        <p class="text-sm text-muted-foreground">Receive signed real-time notifications for payments and subscriptions.</p>
        <button
          type="button"
          :disabled="!activeStoreId"
          class="inline-flex items-center gap-2 rounded-full bg-primary px-4 py-2 text-sm font-medium text-primary-foreground transition hover:opacity-90 disabled:opacity-50"
          @click="dialogOpen = true"
        >
          <PlusIcon class="size-4" />
          <span>Add Endpoint</span>
        </button>
      </div>

      <p v-if="error && !dialogOpen" class="text-sm text-destructive">{{ error }}</p>
      <p v-if="message" class="text-sm text-primary">{{ message }}</p>

      <AppDialog
        v-model:open="dialogOpen"
        title="Add Webhook Endpoint"
        description="Subscribe an HTTPS URL to receive signed Kasway events."
        max-width="max-w-3xl"
      >
        <form class="space-y-5" @submit.prevent="createEndpoint">
          <div>
            <label for="wh-url" class="block text-xs uppercase tracking-widest text-muted-foreground mb-1.5">
              Endpoint URL
            </label>
            <input
              id="wh-url"
              v-model="url"
              type="url"
              required
              placeholder="https://example.com/webhooks/kasway"
              class="w-full rounded-full border border-border bg-background px-4 py-2.5 text-sm focus:border-primary focus:outline-none"
            />
          </div>
          <div class="space-y-2">
            <span class="block text-xs uppercase tracking-widest text-muted-foreground">Events</span>
            <div class="grid gap-2 sm:grid-cols-2 lg:grid-cols-3">
              <label
                v-for="ev in allEvents"
                :key="ev"
                class="flex cursor-pointer items-center gap-2 border px-3 py-2 text-xs transition-colors"
                :class="
                  selectedEvents.includes(ev)
                    ? 'border-primary/60 bg-primary/10'
                    : 'border-border bg-background/60 hover:bg-accent/40'
                "
              >
                <input v-model="selectedEvents" type="checkbox" :value="ev" class="accent-primary" />
                <span class="font-mono">{{ ev }}</span>
              </label>
            </div>
          </div>
          <p v-if="error" class="text-sm text-destructive">{{ error }}</p>
          <div class="flex justify-end gap-2 pt-2 border-t border-border">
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
              {{ creating ? "Adding..." : "Add Endpoint" }}
            </button>
          </div>
        </form>
      </AppDialog>

      <div class="rounded-xl border border-border bg-card overflow-hidden">
        <div class="border-b border-border px-6 py-4">
          <h2 class="text-base font-semibold">Endpoints</h2>
        </div>
        <div v-if="loading" class="p-6 text-sm text-muted-foreground">Loading endpoints...</div>
        <div v-else-if="endpoints.length === 0" class="p-6 text-sm text-muted-foreground">No endpoints configured.</div>
        <div v-else class="divide-y divide-border">
          <div v-for="ep in endpoints" :key="ep.public_id || ep.id" class="flex flex-wrap items-center justify-between gap-3 px-6 py-4">
            <div class="min-w-0">
              <p class="truncate font-mono text-sm">{{ ep.url }}</p>
              <p class="mt-1 text-xs text-muted-foreground">{{ (ep.events || []).join(", ") }}</p>
            </div>
            <div class="flex gap-2">
              <button
                type="button"
                class="rounded-lg border border-border px-2.5 py-1 text-xs hover:bg-accent"
                @click="sendTestEvent(ep.public_id || ep.id)"
              >
                Send Test
              </button>
              <button
                type="button"
                class="rounded-lg border border-border px-2.5 py-1 text-xs hover:bg-accent"
                @click="rotateSecret(ep.public_id || ep.id)"
              >
                Rotate Secret
              </button>
            </div>
          </div>
        </div>
      </div>

      <div class="grid gap-6 lg:grid-cols-2">
        <div class="rounded-xl border border-border bg-card overflow-hidden">
          <div class="border-b border-border px-6 py-4">
            <h2 class="text-base font-semibold">Recent Events</h2>
          </div>
          <div v-if="events.length === 0" class="p-6 text-sm text-muted-foreground">No events yet.</div>
          <ul v-else class="divide-y divide-border text-xs">
            <li v-for="ev in events.slice(0, 15)" :key="ev.public_id || ev.id" class="px-6 py-3 flex justify-between gap-2">
              <span class="font-mono">{{ ev.event_type || ev.type }}</span>
              <span class="text-muted-foreground">{{ ev.created_at }}</span>
            </li>
          </ul>
        </div>

        <div class="rounded-xl border border-border bg-card overflow-hidden">
          <div class="border-b border-border px-6 py-4">
            <h2 class="text-base font-semibold">Recent Deliveries</h2>
          </div>
          <div v-if="deliveries.length === 0" class="p-6 text-sm text-muted-foreground">No deliveries yet.</div>
          <ul v-else class="divide-y divide-border text-xs">
            <li v-for="del in deliveries.slice(0, 15)" :key="del.public_id || del.id" class="px-6 py-3 flex items-center justify-between gap-2">
              <span>{{ del.status }} ({{ del.response_status ?? "—" }})</span>
              <button
                type="button"
                class="rounded border border-border px-2 py-0.5 hover:bg-accent"
                @click="replayDelivery(del.public_id || del.id)"
              >
                Replay
              </button>
            </li>
          </ul>
        </div>
      </div>
    </div>
  </DashboardLayout>
</template>
