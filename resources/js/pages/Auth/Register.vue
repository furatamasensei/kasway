<script setup lang="ts">
import { ref } from "vue";
import { Head, Link, router } from "@inertiajs/vue3";
import { ArrowRightIcon, ShieldCheckIcon } from "lucide-vue-next";
import LandingLabel from "@/components/LandingLabel.vue";
import LandingSection from "@/components/LandingSection.vue";
import LandingLayout from "@/layouts/LandingLayout.vue";
import { useKaswayApi } from "@/composables/useKaswayApi";

const { apiFetch } = useKaswayApi();
const name = ref("");
const email = ref("");
const password = ref("");
const turnstileToken = ref("");
const loading = ref(false);
const error = ref("");
const success = ref("");

async function submit() {
  error.value = "";
  success.value = "";
  loading.value = true;
  try {
    await apiFetch("/register", {
      method: "POST",
      body: {
        name: name.value,
        email: email.value,
        password: password.value,
        token: turnstileToken.value || "dev",
      },
    });
    success.value = "Account created! Redirecting to sign in...";
    setTimeout(() => router.visit("/sign-in"), 900);
  } catch (err: any) {
    error.value = err?.message || "Registration failed.";
  } finally {
    loading.value = false;
  }
}
</script>

<template>
  <Head><title>Create Account | Kasway</title></Head>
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
              <LandingLabel tone="primary">Merchant Onboarding</LandingLabel>
              <h1 class="text-3xl md:text-5xl leading-tight tracking-tight">
                Start accepting<br />
                <span class="text-primary">programmable</span> payments
              </h1>
              <p class="max-w-md text-sm md:text-base leading-relaxed text-muted-foreground">
                Create your merchant account to issue KPR-1 payment intents, manage stores, and receive signed webhooks with 1-second finality on Kaspa.
              </p>
            </div>
            <div class="flex items-center gap-3 border-t border-border pt-6 text-xs text-muted-foreground">
              <ShieldCheckIcon class="size-4 shrink-0 text-primary" />
              <span>2% flat platform fee. Zero custody between payer and merchant.</span>
            </div>
          </div>

          <!-- Right form column -->
          <div class="lg:col-span-6 p-8 md:p-14 bg-background/60 backdrop-blur-xl flex flex-col justify-center">
            <form class="w-full max-w-md mx-auto space-y-5" @submit.prevent="submit">
              <div>
                <label for="register-name" class="block text-xs uppercase tracking-widest text-muted-foreground mb-2">
                  Name
                </label>
                <input
                  id="register-name"
                  v-model="name"
                  type="text"
                  required
                  autocomplete="name"
                  placeholder="Acme Commerce"
                  class="w-full rounded-full border border-border bg-background/80 px-5 py-3 text-sm backdrop-blur-md transition focus:border-primary focus:outline-none"
                />
              </div>

              <div>
                <label for="register-email" class="block text-xs uppercase tracking-widest text-muted-foreground mb-2">
                  Email
                </label>
                <input
                  id="register-email"
                  v-model="email"
                  type="email"
                  required
                  autocomplete="email"
                  placeholder="merchant@example.com"
                  class="w-full rounded-full border border-border bg-background/80 px-5 py-3 text-sm backdrop-blur-md transition focus:border-primary focus:outline-none"
                />
              </div>

              <div>
                <label for="register-password" class="block text-xs uppercase tracking-widest text-muted-foreground mb-2">
                  Password (min 8 chars)
                </label>
                <input
                  id="register-password"
                  v-model="password"
                  type="password"
                  minlength="8"
                  required
                  autocomplete="new-password"
                  placeholder="Create a strong password"
                  class="w-full rounded-full border border-border bg-background/80 px-5 py-3 text-sm backdrop-blur-md transition focus:border-primary focus:outline-none"
                />
              </div>

              <div
                v-if="error"
                class="border border-destructive/40 bg-destructive/10 px-4 py-3 text-sm text-destructive"
              >
                {{ error }}
              </div>

              <div
                v-if="success"
                class="border border-primary/40 bg-primary/10 px-4 py-3 text-sm text-primary"
              >
                {{ success }}
              </div>

              <button
                type="submit"
                :disabled="loading"
                class="inline-flex w-full h-11 items-center justify-center gap-2 rounded-full bg-primary px-6 text-sm font-medium text-primary-foreground transition hover:opacity-90 disabled:opacity-50"
              >
                <span>{{ loading ? "Creating account..." : "Create account" }}</span>
                <ArrowRightIcon v-if="!loading" class="size-4" />
              </button>

              <p class="pt-4 border-t border-border text-center text-sm text-muted-foreground">
                Already have an account?
                <Link href="/sign-in" class="text-primary hover:underline ml-1">Sign in</Link>
              </p>
            </form>
          </div>
        </div>
      </LandingSection>
    </div>
  </LandingLayout>
</template>
