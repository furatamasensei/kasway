<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { Head, Link } from "@inertiajs/vue3";
import { CheckCircle2Icon, ShieldCheckIcon, StoreIcon, WebhookIcon } from "lucide-vue-next";
import LandingLabel from "@/components/LandingLabel.vue";
import LandingSection from "@/components/LandingSection.vue";
import LandingLayout from "@/layouts/LandingLayout.vue";
import { useKaswayApi } from "@/composables/useKaswayApi";

interface OAuthClientProp {
  client_id: string;
  name: string;
  redirect_uri: string;
}

interface OAuthParams {
  client_id: string;
  redirect_uri: string;
  code_challenge: string;
  code_challenge_method: string;
  scope: string;
  state: string;
  webhook_url: string;
}

const props = defineProps<{
  client: OAuthClientProp | null;
  error: string | null;
  scopes: string[];
  params: OAuthParams;
}>();

const { currentUser, isAuthenticated, stores, apiFetch, loadContext } = useKaswayApi();
const selectedStoreId = ref("");
const checking = ref(false);
const submitting = ref(false);
const localError = ref("");

const redirectHost = computed(() => {
  if (!props.client?.redirect_uri) return "";
  try {
    return new URL(props.client.redirect_uri).host;
  } catch {
    return "";
  }
});

const displayError = computed(() => localError.value || props.error || "");

const signInUrl = computed(() => {
  if (typeof window === "undefined") return "/sign-in";
  return `/sign-in?redirect=${encodeURIComponent(window.location.pathname + window.location.search)}`;
});

async function approve() {
  if (!props.client || !selectedStoreId.value) return;
  localError.value = "";
  submitting.value = true;
  try {
    const res = await apiFetch<{ redirect_url: string }>("/oauth/authorize", {
      method: "POST",
      body: {
        client_id: props.params.client_id,
        redirect_uri: props.params.redirect_uri,
        code_challenge: props.params.code_challenge,
        code_challenge_method: props.params.code_challenge_method,
        store_id: selectedStoreId.value,
        scopes: props.scopes,
        state: props.params.state || undefined,
        webhook_url: props.params.webhook_url || undefined,
      },
    });
    if (!res?.redirect_url) {
      throw new Error("Server did not return a redirect URL.");
    }
    window.location.href = res.redirect_url;
  } catch (err: any) {
    localError.value = err?.message || "Authorization failed.";
    submitting.value = false;
  }
}

function cancel() {
  if (!props.client) return;
  const target = new URL(props.client.redirect_uri);
  target.searchParams.set("error", "access_denied");
  if (props.params.state) {
    target.searchParams.set("state", props.params.state);
  }
  window.location.href = target.toString();
}

onMounted(async () => {
  if (!props.client || !isAuthenticated.value) return;
  checking.value = true;
  try {
    await loadContext(true);
    if (stores.value?.length && !selectedStoreId.value) {
      selectedStoreId.value = stores.value[0].public_id;
    }
  } finally {
    checking.value = false;
  }
});
</script>

<template>
  <Head><title>Connect with Kasway</title></Head>
  <LandingLayout>
    <div class="relative overflow-hidden border-b border-border pt-20 md:pt-28 pb-16 md:pb-24">
      <div
        class="pointer-events-none absolute inset-0 opacity-30"
        style="background: radial-gradient(60% 45% at 50% 0%, color-mix(in oklch, var(--primary) 28%, transparent) 0%, transparent 75%);"
      />
      <LandingSection class="relative z-10 border-y">
        <div class="grid grid-cols-1 lg:grid-cols-12">
          <div class="lg:col-span-6 p-8 md:p-14 border-b lg:border-b-0 lg:border-r border-border flex flex-col justify-between gap-10">
            <div class="space-y-6">
              <LandingLabel tone="primary">OAuth 2.0 Authorization</LandingLabel>
              <h1 class="text-3xl md:text-5xl leading-tight tracking-tight">
                Connect<br />
                <span class="text-primary">{{ client?.name || "Partner App" }}</span>
              </h1>
              <p class="max-w-md text-sm md:text-base leading-relaxed text-muted-foreground">
                Grant this application store-scoped access to receive Kaspa payments directly into your selected store's wallet.
              </p>
            </div>
            <div class="flex items-center gap-3 border-t border-border pt-6 text-xs text-muted-foreground">
              <ShieldCheckIcon class="size-4 shrink-0 text-primary" />
              <span v-if="redirectHost">You will be redirected back to {{ redirectHost }}.</span>
              <span v-else>Non-custodial by design. Private keys never leave your wallet.</span>
            </div>
          </div>

          <div class="lg:col-span-6 p-8 md:p-14 bg-background/60 backdrop-blur-xl flex flex-col justify-center gap-6">
            <div v-if="displayError" class="rounded-md border border-destructive/40 bg-destructive/10 px-4 py-3 text-sm text-destructive">
              {{ displayError }}
            </div>

            <template v-if="client && !props.error">
              <div v-if="!isAuthenticated" class="space-y-4">
                <p class="text-sm text-muted-foreground">
                  Sign in to your Kasway merchant account to choose a store and approve access.
                </p>
                <Link
                  :href="signInUrl"
                  class="inline-flex w-full items-center justify-center rounded-md bg-primary px-4 py-2.5 text-sm font-medium text-primary-foreground hover:opacity-90"
                >
                  Sign in to continue
                </Link>
              </div>

              <div v-else-if="checking" class="text-sm text-muted-foreground">
                Loading your stores...
              </div>

              <div v-else class="space-y-5">
                <div class="text-xs text-muted-foreground">
                  Signed in as <span class="font-medium text-foreground">{{ currentUser?.email }}</span>
                </div>

                <div class="space-y-2">
                  <label class="flex items-center gap-2 text-xs font-medium uppercase tracking-wider text-muted-foreground">
                    <StoreIcon class="size-3.5" /> Select Store
                  </label>
                  <select
                    v-model="selectedStoreId"
                    class="w-full rounded-md border border-border bg-background px-3 py-2 text-sm"
                  >
                    <option v-for="store in stores" :key="store.public_id" :value="store.public_id">
                      {{ store.name }} ({{ store.public_id }})
                    </option>
                  </select>
                </div>

                <div class="space-y-2">
                  <div class="text-xs font-medium uppercase tracking-wider text-muted-foreground">
                    Requested Scopes
                  </div>
                  <ul class="space-y-1.5 rounded-md border border-border bg-background/50 p-3 text-xs">
                    <li v-for="s in scopes" :key="s" class="flex items-center gap-2">
                      <CheckCircle2Icon class="size-3.5 shrink-0 text-primary" />
                      <code>{{ s }}</code>
                    </li>
                  </ul>
                </div>

                <div v-if="params.webhook_url" class="flex items-start gap-2 rounded-md border border-border bg-background/50 p-3 text-xs">
                  <WebhookIcon class="mt-0.5 size-3.5 shrink-0 text-primary" />
                  <div>
                    <div class="font-medium text-foreground">Webhook endpoint will be created</div>
                    <code class="break-all text-muted-foreground">{{ params.webhook_url }}</code>
                  </div>
                </div>

                <div class="flex gap-3 pt-2">
                  <button
                    type="button"
                    :disabled="submitting || !selectedStoreId"
                    class="flex-1 rounded-md bg-primary px-4 py-2.5 text-sm font-medium text-primary-foreground hover:opacity-90 disabled:opacity-50"
                    @click="approve"
                  >
                    {{ submitting ? "Connecting..." : "Approve" }}
                  </button>
                  <button
                    type="button"
                    :disabled="submitting"
                    class="rounded-md border border-border px-4 py-2.5 text-sm font-medium hover:bg-muted disabled:opacity-50"
                    @click="cancel"
                  >
                    Cancel
                  </button>
                </div>
              </div>
            </template>
          </div>
        </div>
      </LandingSection>
    </div>
  </LandingLayout>
</template>
