<script setup lang="ts">
import { onMounted, ref } from "vue";
import { Head } from "@inertiajs/vue3";
import DashboardLayout from "@/layouts/DashboardLayout.vue";
import { useKaswayApi } from "@/composables/useKaswayApi";

const { apiFetch, extractList } = useKaswayApi();
const keys = ref<Array<Record<string, any>>>([]);
const loading = ref(false);
const creating = ref(false);
const error = ref("");
const message = ref("");
const revealedSecret = ref("");

const allScopes = [
  {
    value: "commerce:invoices:read",
    title: "Read invoices",
    subtitle: "View invoices, line items, and payment statuses.",
  },
  {
    value: "commerce:invoices:write",
    title: "Manage invoices",
    subtitle: "Create and cancel invoices and payment links.",
  },
  {
    value: "commerce:subscriptions:read",
    title: "Read subscriptions",
    subtitle: "View plans, customers, and active subscriptions.",
  },
  {
    value: "commerce:subscriptions:write",
    title: "Manage subscriptions",
    subtitle: "Create plans, enroll customers, and pause or cancel.",
  },
  {
    value: "payments:read",
    title: "Read payments",
    subtitle: "Inspect payment intents, confirmations, and proofs.",
  },
  {
    value: "payments:write",
    title: "Manage payments",
    subtitle: "Finalize intents and submit payment transactions.",
  },
  {
    value: "webhooks:manage",
    title: "Manage webhooks",
    subtitle: "Configure endpoints, rotate secrets, and replay events.",
  },
  {
    value: "metrics:read",
    title: "Read metrics",
    subtitle: "Access store overview totals and analytics.",
  },
  {
    value: "mcp:read",
    title: "MCP general access",
    subtitle: "Allow AI agents to query general store context.",
  },
  {
    value: "mcp:stores:read",
    title: "MCP read stores",
    subtitle: "Let AI agents inspect store profiles and setup.",
  },
  {
    value: "mcp:invoices:read",
    title: "MCP read invoices",
    subtitle: "Let AI agents look up invoice details and statuses.",
  },
  {
    value: "mcp:kpr1:read",
    title: "MCP read KPR-1",
    subtitle: "Let AI agents verify KPR-1 intents and settlement proofs.",
  },
  {
    value: "mcp:webhooks:read",
    title: "MCP read webhooks",
    subtitle: "Let AI agents inspect webhook events and deliveries.",
  },
  {
    value: "mcp:subscriptions:read",
    title: "MCP read subscriptions",
    subtitle: "Let AI agents inspect plans and recurring billing status.",
  },
];

const name = ref("");
const selectedScopes = ref<string[]>([
  "commerce:invoices:read",
  "commerce:invoices:write",
  "payments:read",
]);

async function loadKeys() {
  loading.value = true;
  error.value = "";
  try {
    const res = await apiFetch<any>("/api-keys");
    keys.value = extractList(res);
  } catch (err: any) {
    error.value = err?.message || "Failed to load API keys.";
  } finally {
    loading.value = false;
  }
}

async function createKey() {
  if (selectedScopes.value.length === 0) {
    error.value = "Select at least one scope.";
    return;
  }
  creating.value = true;
  error.value = "";
  message.value = "";
  revealedSecret.value = "";
  try {
    const res = await apiFetch<any>("/api-keys", {
      method: "POST",
      body: { name: name.value, scopes: selectedScopes.value },
    });
    revealedSecret.value = res?.plain_text || "";
    name.value = "";
    message.value = "API key created. Copy the secret now — it will not be shown again.";
    await loadKeys();
  } catch (err: any) {
    error.value = err?.message || "Failed to create API key.";
  } finally {
    creating.value = false;
  }
}

async function rotateKey(id: string) {
  error.value = "";
  message.value = "";
  revealedSecret.value = "";
  try {
    const res = await apiFetch<any>(`/api-keys/${id}/rotation`, { method: "POST" });
    revealedSecret.value = res?.plain_text || "";
    message.value = "API key rotated. Copy the new secret now.";
    await loadKeys();
  } catch (err: any) {
    error.value = err?.message || "Failed to rotate API key.";
  }
}

async function revokeKey(id: string) {
  error.value = "";
  message.value = "";
  try {
    await apiFetch(`/api-keys/${id}`, { method: "DELETE" });
    message.value = "API key revoked.";
    await loadKeys();
  } catch (err: any) {
    error.value = err?.message || "Failed to revoke API key.";
  }
}

async function copySecret() {
  if (!revealedSecret.value || typeof navigator === "undefined") return;
  await navigator.clipboard.writeText(revealedSecret.value);
  message.value = "Secret copied to clipboard.";
}

onMounted(loadKeys);
</script>

<template>
  <Head><title>API Keys | Kasway Dashboard</title></Head>
  <DashboardLayout title="API Keys">
    <div class="space-y-6">
      <div v-if="revealedSecret" class="rounded-xl border border-primary/50 bg-primary/10 p-5 space-y-2">
        <p class="text-sm font-semibold text-primary">Save this API key secret now</p>
        <div class="flex items-center gap-2">
          <code class="flex-1 overflow-x-auto rounded-lg border border-border bg-background px-3 py-2 text-xs">
            {{ revealedSecret }}
          </code>
          <button
            type="button"
            class="rounded-lg bg-primary px-3 py-2 text-xs font-medium text-primary-foreground"
            @click="copySecret"
          >
            Copy
          </button>
        </div>
      </div>

      <div class="rounded-xl border border-border bg-card p-6 space-y-4">
        <h2 class="text-base font-semibold">Create API Key</h2>
        <form class="space-y-4" @submit.prevent="createKey">
          <div class="flex flex-wrap gap-3">
            <input
              v-model="name"
              type="text"
              required
              placeholder="Key name (e.g. Production Server)"
              class="min-w-64 flex-1 rounded-lg border border-border bg-background px-3.5 py-2 text-sm focus:border-primary focus:outline-none"
            />
            <button
              type="submit"
              :disabled="creating"
              class="rounded-lg bg-primary px-5 py-2 text-sm font-medium text-primary-foreground hover:opacity-90 disabled:opacity-50"
            >
              {{ creating ? "Creating..." : "Create Key" }}
            </button>
          </div>
          <div class="grid gap-3 sm:grid-cols-2">
            <label
              v-for="scope in allScopes"
              :key="scope.value"
              class="flex cursor-pointer items-start gap-3 rounded-lg border px-3.5 py-3 transition-colors"
              :class="
                selectedScopes.includes(scope.value)
                  ? 'border-primary/60 bg-primary/10'
                  : 'border-border bg-background/60 hover:bg-accent/40'
              "
            >
              <input
                v-model="selectedScopes"
                type="checkbox"
                :value="scope.value"
                class="mt-0.5 accent-primary shrink-0"
              />
              <span class="min-w-0 flex-1 space-y-0.5">
                <span class="block text-sm font-medium text-foreground">{{ scope.title }}</span>
                <span class="block text-xs text-muted-foreground leading-relaxed">{{ scope.subtitle }}</span>
                <span class="block font-mono text-[11px] text-muted-foreground/75 pt-0.5">{{ scope.value }}</span>
              </span>
            </label>
          </div>
        </form>
        <p v-if="error" class="text-sm text-destructive">{{ error }}</p>
        <p v-if="message" class="text-sm text-primary">{{ message }}</p>
      </div>

      <div class="rounded-xl border border-border bg-card overflow-hidden">
        <div class="border-b border-border px-6 py-4">
          <h2 class="text-base font-semibold">Issued Keys</h2>
        </div>
        <div v-if="loading" class="p-6 text-sm text-muted-foreground">Loading keys...</div>
        <div v-else-if="keys.length === 0" class="p-6 text-sm text-muted-foreground">No API keys yet.</div>
        <div v-else class="overflow-x-auto">
          <table class="w-full text-left text-sm">
            <thead class="border-b border-border text-xs uppercase text-muted-foreground">
              <tr>
                <th class="px-6 py-3">Name</th>
                <th class="px-6 py-3">Prefix</th>
                <th class="px-6 py-3">Status</th>
                <th class="px-6 py-3 text-right">Actions</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-border">
              <tr v-for="key in keys" :key="key.public_id || key.id">
                <td class="px-6 py-3 font-medium">{{ key.name }}</td>
                <td class="px-6 py-3 font-mono text-xs">{{ key.prefix }}</td>
                <td class="px-6 py-3">
                  <span class="rounded-full border border-border px-2.5 py-0.5 text-xs">
                    {{ key.revoked_at ? "revoked" : "active" }}
                  </span>
                </td>
                <td class="px-6 py-3 text-right space-x-2">
                  <button
                    v-if="!key.revoked_at"
                    type="button"
                    class="rounded-lg border border-border px-2.5 py-1 text-xs hover:bg-accent"
                    @click="rotateKey(key.public_id || key.id)"
                  >
                    Rotate
                  </button>
                  <button
                    v-if="!key.revoked_at"
                    type="button"
                    class="rounded-lg border border-border px-2.5 py-1 text-xs text-destructive hover:bg-accent"
                    @click="revokeKey(key.public_id || key.id)"
                  >
                    Revoke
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
