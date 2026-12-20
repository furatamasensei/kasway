<script setup lang="ts">
import { ref } from "vue";
import { Head, Link, router } from "@inertiajs/vue3";
import IconKasway from "@/components/IconKasway.vue";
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
  <div class="min-h-screen flex items-center justify-center bg-background px-4 py-12">
    <div class="w-full max-w-md rounded-2xl border border-border bg-card p-8">
      <Link href="/" class="flex items-center gap-2.5 font-semibold mb-8">
        <IconKasway class="size-8" />
        <span class="text-lg">Kasway</span>
      </Link>
      <h1 class="text-2xl font-bold tracking-tight">Create Merchant Account</h1>
      <p class="mt-2 text-sm text-muted-foreground">Start accepting non-custodial Kaspa payments.</p>

      <form class="mt-6 space-y-4" @submit.prevent="submit">
        <div>
          <label class="block text-sm font-medium mb-1.5">Name</label>
          <input
            v-model="name"
            type="text"
            required
            class="w-full rounded-lg border border-border bg-background px-3.5 py-2.5 text-sm focus:border-primary focus:outline-none"
          />
        </div>
        <div>
          <label class="block text-sm font-medium mb-1.5">Email</label>
          <input
            v-model="email"
            type="email"
            required
            class="w-full rounded-lg border border-border bg-background px-3.5 py-2.5 text-sm focus:border-primary focus:outline-none"
          />
        </div>
        <div>
          <label class="block text-sm font-medium mb-1.5">Password (min 8 chars)</label>
          <input
            v-model="password"
            type="password"
            minlength="8"
            required
            class="w-full rounded-lg border border-border bg-background px-3.5 py-2.5 text-sm focus:border-primary focus:outline-none"
          />
        </div>
        <div v-if="error" class="rounded-lg border border-destructive/40 bg-destructive/10 px-3.5 py-2.5 text-sm text-destructive">
          {{ error }}
        </div>
        <div v-if="success" class="rounded-lg border border-primary/40 bg-primary/10 px-3.5 py-2.5 text-sm text-primary">
          {{ success }}
        </div>
        <button
          type="submit"
          :disabled="loading"
          class="w-full h-10 rounded-lg bg-primary text-sm font-medium text-primary-foreground transition hover:opacity-90 disabled:opacity-50"
        >
          {{ loading ? "Creating account..." : "Create account" }}
        </button>
      </form>

      <p class="mt-6 text-center text-sm text-muted-foreground">
        Already have an account?
        <Link href="/sign-in" class="text-primary hover:underline">Sign in</Link>
      </p>
    </div>
  </div>
</template>
