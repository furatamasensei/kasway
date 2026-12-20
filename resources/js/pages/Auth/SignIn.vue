<script setup lang="ts">
import { ref } from "vue";
import { Head, Link, router } from "@inertiajs/vue3";
import IconKasway from "@/components/IconKasway.vue";
import { useKaswayApi } from "@/composables/useKaswayApi";

const { apiFetch, setToken, loadContext } = useKaswayApi();
const email = ref("");
const password = ref("");
const turnstileToken = ref("");
const loading = ref(false);
const error = ref("");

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
  <div class="min-h-screen flex items-center justify-center bg-background px-4 py-12">
    <div class="w-full max-w-md rounded-2xl border border-border bg-card p-8">
      <Link href="/" class="flex items-center gap-2.5 font-semibold mb-8">
        <IconKasway class="size-8" />
        <span class="text-lg">Kasway</span>
      </Link>
      <h1 class="text-2xl font-bold tracking-tight">Sign in to Dashboard</h1>
      <p class="mt-2 text-sm text-muted-foreground">Manage your stores, invoices, API keys, and webhooks.</p>

      <form class="mt-6 space-y-4" @submit.prevent="submit">
        <div>
          <label class="block text-sm font-medium mb-1.5">Email</label>
          <input
            v-model="email"
            type="email"
            required
            autocomplete="email"
            class="w-full rounded-lg border border-border bg-background px-3.5 py-2.5 text-sm focus:border-primary focus:outline-none"
          />
        </div>
        <div>
          <label class="block text-sm font-medium mb-1.5">Password</label>
          <input
            v-model="password"
            type="password"
            required
            autocomplete="current-password"
            class="w-full rounded-lg border border-border bg-background px-3.5 py-2.5 text-sm focus:border-primary focus:outline-none"
          />
        </div>
        <div v-if="error" class="rounded-lg border border-destructive/40 bg-destructive/10 px-3.5 py-2.5 text-sm text-destructive">
          {{ error }}
        </div>
        <button
          type="submit"
          :disabled="loading"
          class="w-full h-10 rounded-lg bg-primary text-sm font-medium text-primary-foreground transition hover:opacity-90 disabled:opacity-50"
        >
          {{ loading ? "Signing in..." : "Sign in" }}
        </button>
      </form>

      <p class="mt-6 text-center text-sm text-muted-foreground">
        New to Kasway?
        <Link href="/register" class="text-primary hover:underline">Create merchant account</Link>
      </p>
    </div>
  </div>
</template>
