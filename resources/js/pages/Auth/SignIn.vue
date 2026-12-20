<script setup lang="ts">
import { ref } from "vue";
import { Head, Link, router } from "@inertiajs/vue3";
import { ArrowRightIcon, ShieldCheckIcon } from "lucide-vue-next";
import LandingLabel from "@/components/LandingLabel.vue";
import LandingSection from "@/components/LandingSection.vue";
import LandingLayout from "@/layouts/LandingLayout.vue";
import { useKaswayApi } from "@/composables/useKaswayApi";

const { apiFetch, setToken, loadContext } = useKaswayApi();
const email = ref("");
const password = ref("");
const turnstileToken = ref("");
const loading = ref(false);
const error = ref("");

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
    const cliCallback = getSafeCliCallback();
    if (cliCallback) {
      const target = new URL(cliCallback);
      target.searchParams.set("token", issued);
      window.location.href = target.toString();
      return;
    }
    await loadContext(true);
    router.visit("/dashboard");
  } catch (err: any) {
    error.value = err?.message || "Sign in failed.";
  } finally {
    loading.value = false;
  }
}
</script>

<template>
  <Head><title>Sign in | Kasway</title></Head>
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
              <LandingLabel tone="primary">Merchant Dashboard</LandingLabel>
              <h1 class="text-3xl md:text-5xl leading-tight tracking-tight">
                Sign in to<br />
                your <span class="text-primary">Kasway</span> workspace
              </h1>
              <p class="max-w-md text-sm md:text-base leading-relaxed text-muted-foreground">
                Configure stores, payout scripts, signed webhooks, scoped API keys, and regional pricing from one non-custodial dashboard.
              </p>
            </div>
            <div class="flex items-center gap-3 border-t border-border pt-6 text-xs text-muted-foreground">
              <ShieldCheckIcon class="size-4 shrink-0 text-primary" />
              <span>Non-custodial by design. Private keys never leave your wallet.</span>
            </div>
          </div>

          <!-- Right form column -->
          <div class="lg:col-span-6 p-8 md:p-14 bg-background/60 backdrop-blur-xl flex flex-col justify-center">
            <form class="w-full max-w-md mx-auto space-y-5" @submit.prevent="submit">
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
