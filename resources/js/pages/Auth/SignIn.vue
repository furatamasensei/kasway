<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { Head, Link, router } from "@inertiajs/vue3";
import { ArrowRightIcon, CheckCircle2Icon, ShieldCheckIcon, TerminalIcon } from "lucide-vue-next";
import LandingLabel from "@/components/LandingLabel.vue";
import LandingSection from "@/components/LandingSection.vue";
import LandingLayout from "@/layouts/LandingLayout.vue";
import { useKaswayApi } from "@/composables/useKaswayApi";

const { token, currentUser, isAuthenticated, apiFetch, setToken, loadContext } = useKaswayApi();
const email = ref("");
const password = ref("");
const turnstileToken = ref("");
const loading = ref(false);
const checkingSession = ref(false);
const authorizing = ref(false);
const error = ref("");
const cliCallback = ref<string | null>(null);

function getSafeCliCallback(): string | null {
  if (typeof window === "undefined") return null;
  const raw = new URLSearchParams(window.location.search).get("cli_callback");
  if (!raw) return null;
  try {
    const parsed = new URL(raw);
    if (
      parsed.protocol === "http:" &&
      (parsed.hostname === "127.0.0.1" || parsed.hostname === "localhost")
    ) {
      return parsed.toString();
    }
  } catch {
    return null;
  }
  return null;
}

const callbackHost = computed(() => {
  if (!cliCallback.value) return "";
  try {
    return new URL(cliCallback.value).host;
  } catch {
    return "";
  }
});

const showCliAuthorize = computed(
  () => Boolean(cliCallback.value) && isAuthenticated.value && Boolean(currentUser.value),
);

function authorizeCli() {
  if (!cliCallback.value || !token.value) return;
  authorizing.value = true;
  const target = new URL(cliCallback.value);
  target.searchParams.set("token", token.value);
  window.location.href = target.toString();
}

function switchAccount() {
  setToken("");
  currentUser.value = null;
  error.value = "";
}

async function submit() {
  error.value = "";
  loading.value = true;
  try {
    const res = await apiFetch<any>("/login", {
      method: "POST",
      body: { email: email.value, password: password.value, token: turnstileToken.value || "dev" },
    });
    const issued = res?.token ?? res?.access_token ?? "";
    if (!issued) throw new Error("No bearer token returned by server.");
    setToken(issued);
    await loadContext(true);
    if (cliCallback.value) {
      return;
    }
    const redirect = new URLSearchParams(window.location.search).get("redirect");
    if (redirect && redirect.startsWith("/") && !redirect.startsWith("//")) {
      window.location.href = redirect;
      return;
    }
    router.visit("/dashboard");
  } catch (err: any) {
    error.value = err?.message || "Sign in failed.";
  } finally {
    loading.value = false;
  }
}

onMounted(async () => {
  cliCallback.value = getSafeCliCallback();
  if (cliCallback.value && isAuthenticated.value) {
    checkingSession.value = true;
    try {
      await loadContext(true);
    } finally {
      checkingSession.value = false;
    }
  }
});
</script>

<template>
  <Head><title>{{ showCliAuthorize ? "Authorize Kasway CLI" : "Sign in" }} | Kasway</title></Head>
  <LandingLayout>
    <div class="relative overflow-hidden border-b border-border pt-20 md:pt-28 pb-16 md:pb-24">
      <div
        class="pointer-events-none absolute inset-0 opacity-30"
        style="background: radial-gradient(60% 45% at 50% 0%, color-mix(in oklch, var(--primary) 28%, transparent) 0%, transparent 75%);"
      />
      <LandingSection class="relative z-10 border-y">
        <div class="grid grid-cols-1 lg:grid-cols-12">
          <!-- Left narrative column matching kasway-v2 hairline grid -->
          <div class="lg:col-span-6 p-8 md:p-14 border-b lg:border-b-0 lg:border-r border-border flex flex-col justify-between gap-10">
            <div class="space-y-6">
              <LandingLabel tone="primary">
                {{ cliCallback ? "CLI Authorization" : "Merchant Dashboard" }}
              </LandingLabel>
              <h1 v-if="cliCallback" class="text-3xl md:text-5xl leading-tight tracking-tight">
                Authorize<br />
                <span class="text-primary">kasway-cli</span>
              </h1>
              <h1 v-else class="text-3xl md:text-5xl leading-tight tracking-tight">
                Sign in to<br />
                your <span class="text-primary">Kasway</span> workspace
              </h1>
              <p v-if="cliCallback" class="max-w-md text-sm md:text-base leading-relaxed text-muted-foreground">
                Grant your local terminal session access to manage stores, invoices, payment links, API keys, and webhooks on your behalf.
              </p>
              <p v-else class="max-w-md text-sm md:text-base leading-relaxed text-muted-foreground">
                Configure stores, payout scripts, signed webhooks, scoped API keys, and regional pricing from one non-custodial dashboard.
              </p>
            </div>
            <div class="flex items-center gap-3 border-t border-border pt-6 text-xs text-muted-foreground">
              <ShieldCheckIcon class="size-4 shrink-0 text-primary" />
              <span v-if="cliCallback">Token is returned only to your local loopback listener ({{ callbackHost }}).</span>
              <span v-else>Non-custodial by design. Private keys never leave your wallet.</span>
            </div>
          </div>

          <!-- Right column: loading / CLI authorization / sign-in form -->
          <div class="lg:col-span-6 p-8 md:p-14 bg-background/60 backdrop-blur-xl flex flex-col justify-center">
            <div v-if="checkingSession" class="w-full max-w-md mx-auto py-8 text-center text-sm text-muted-foreground">
              Checking existing session...
            </div>

            <!-- CLI Authorization Screen -->
            <div v-else-if="showCliAuthorize" class="w-full max-w-md mx-auto space-y-6">
              <div class="border border-border bg-background/80 p-5 space-y-3">
                <div class="flex items-center gap-3">
                  <div class="flex size-10 items-center justify-center rounded-full bg-primary/15 text-primary">
                    <TerminalIcon class="size-5" />
                  </div>
                  <div class="min-w-0">
                    <p class="text-sm font-medium text-foreground">kasway-cli is requesting access</p>
                    <p class="truncate text-xs font-mono text-muted-foreground">Callback: {{ callbackHost }}</p>
                  </div>
                </div>
                <div class="border-t border-border pt-3 flex items-center gap-2 text-xs text-muted-foreground">
                  <CheckCircle2Icon class="size-4 shrink-0 text-primary" />
                  <span>
                    Signed in as <strong class="text-foreground">{{ currentUser?.email }}</strong>
                  </span>
                </div>
              </div>

              <button
                type="button"
                :disabled="authorizing"
                class="inline-flex w-full h-11 items-center justify-center gap-2 rounded-full bg-primary px-6 text-sm font-medium text-primary-foreground transition hover:opacity-90 disabled:opacity-50"
                @click="authorizeCli"
              >
                <span>{{ authorizing ? "Authorizing..." : "Authorize kasway-cli" }}</span>
                <ArrowRightIcon v-if="!authorizing" class="size-4" />
              </button>

              <button
                type="button"
                class="w-full h-10 rounded-full border border-border text-sm text-muted-foreground transition hover:bg-accent hover:text-foreground"
                @click="switchAccount"
              >
                Use a different account
              </button>
            </div>

            <!-- Standard Sign-In Form -->
            <form v-else class="w-full max-w-md mx-auto space-y-5" @submit.prevent="submit">
              <div>
                <label for="signin-email" class="block text-xs uppercase tracking-widest text-muted-foreground mb-2">
                  Email
                </label>
                <input
                  id="signin-email"
                  v-model="email"
                  type="email"
                  required
                  autocomplete="email"
                  placeholder="merchant@example.com"
                  class="w-full rounded-full border border-border bg-background/80 px-5 py-3 text-sm backdrop-blur-md transition focus:border-primary focus:outline-none"
                />
              </div>

              <div>
                <label for="signin-password" class="block text-xs uppercase tracking-widest text-muted-foreground mb-2">
                  Password
                </label>
                <input
                  id="signin-password"
                  v-model="password"
                  type="password"
                  required
                  autocomplete="current-password"
                  placeholder="Enter your password"
                  class="w-full rounded-full border border-border bg-background/80 px-5 py-3 text-sm backdrop-blur-md transition focus:border-primary focus:outline-none"
                />
              </div>

              <div
                v-if="error"
                class="border border-destructive/40 bg-destructive/10 px-4 py-3 text-sm text-destructive"
              >
                {{ error }}
              </div>

              <button
                type="submit"
                :disabled="loading"
                class="inline-flex w-full h-11 items-center justify-center gap-2 rounded-full bg-primary px-6 text-sm font-medium text-primary-foreground transition hover:opacity-90 disabled:opacity-50"
              >
                <span>{{ loading ? "Signing in..." : "Sign in" }}</span>
                <ArrowRightIcon v-if="!loading" class="size-4" />
              </button>

              <p class="pt-4 border-t border-border text-center text-sm text-muted-foreground">
                New to Kasway?
                <Link href="/register" class="text-primary hover:underline ml-1">Create merchant account</Link>
              </p>
            </form>
          </div>
        </div>
      </LandingSection>
    </div>
  </LandingLayout>
</template>
