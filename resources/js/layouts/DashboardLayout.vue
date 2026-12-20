<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { Link, router, usePage } from "@inertiajs/vue3";
import {
  FileTextIcon,
  GlobeIcon,
  KeyRoundIcon,
  LayoutDashboardIcon,
  LinkIcon,
  LogOutIcon,
  MenuIcon,
  RepeatIcon,
  SettingsIcon,
  StoreIcon,
  WebhookIcon,
  XIcon,
} from "lucide-vue-next";
import IconKasway from "@/components/IconKasway.vue";
import { ApiClientError, useKaswayApi } from "@/composables/useKaswayApi";

const props = defineProps<{
  title?: string;
}>();

const page = usePage();
const currentPath = computed(() => (page.url || "/dashboard").split("?")[0]);
const isSetupRoute = computed(() => currentPath.value === "/dashboard/stores/setup");
const mobileOpen = ref(false);
const gateReady = ref(false);
const onboardingLocked = ref(false);

const {
  activeStoreId,
  stores,
  currentUser,
  isAuthenticated,
  apiFetch,
  setActiveStoreId,
  loadContext,
  logout,
} = useKaswayApi();

const navItems = [
  { label: "Overview", href: "/dashboard", icon: LayoutDashboardIcon },
  { label: "Stores", href: "/dashboard/stores", icon: StoreIcon },
  { label: "Invoices", href: "/dashboard/invoices", icon: FileTextIcon },
  { label: "Payment Links", href: "/dashboard/payment-links", icon: LinkIcon },
  { label: "Subscriptions", href: "/dashboard/subscriptions", icon: RepeatIcon },
  { label: "API Keys", href: "/dashboard/api-keys", icon: KeyRoundIcon },
  { label: "Webhooks", href: "/dashboard/webhooks", icon: WebhookIcon },
  { label: "Regional Pricing", href: "/dashboard/regional-pricing", icon: GlobeIcon },
  { label: "Settings", href: "/dashboard/settings", icon: SettingsIcon },
];

async function enforceOnboarding() {
  if (stores.value.length === 0 || !activeStoreId.value) {
    onboardingLocked.value = true;
    if (!isSetupRoute.value) {
      gateReady.value = false;
      router.visit("/dashboard/stores/setup");
      return;
    }
    gateReady.value = true;
    return;
  }
  try {
    const setup = await apiFetch<any>(`/stores/${activeStoreId.value}/setup`);
    const complete = Boolean(setup?.main_address);
    onboardingLocked.value = !complete;
    if (!complete && !isSetupRoute.value) {
      gateReady.value = false;
      router.visit("/dashboard/stores/setup");
      return;
    }
    gateReady.value = true;
  } catch (err: any) {
    if (err instanceof ApiClientError && err.status === 404) {
      onboardingLocked.value = true;
      if (!isSetupRoute.value) {
        gateReady.value = false;
        router.visit("/dashboard/stores/setup");
        return;
      }
      gateReady.value = true;
    } else {
      gateReady.value = true;
    }
  }
}

async function onStoreChange(event: Event) {
  const value = (event.target as HTMLSelectElement).value;
  setActiveStoreId(value);
  await enforceOnboarding();
}

onMounted(async () => {
  if (!isAuthenticated.value) {
    router.visit("/sign-in");
    return;
  }
  const ok = await loadContext();
  if (ok) {
    await enforceOnboarding();
  }
});
</script>

<template>
  <!-- Focused Onboarding Shell (no sidebar access while onboarding is incomplete) -->
  <div v-if="isSetupRoute && onboardingLocked" class="min-h-screen flex flex-col bg-background text-foreground">
    <header class="sticky top-0 z-30 flex h-16 items-center justify-between border-b border-border bg-background/80 px-6 backdrop-blur-xl">
      <Link href="/" class="flex items-center gap-2.5">
        <IconKasway class="size-8" />
        <span class="text-sm uppercase tracking-widest text-foreground/90">Kasway</span>
      </Link>
      <button
        type="button"
        class="inline-flex items-center gap-2 rounded-full border border-border px-4 py-1.5 text-xs uppercase tracking-wider text-muted-foreground transition hover:bg-accent hover:text-foreground"
        @click="logout"
      >
        <LogOutIcon class="size-3.5" />
        <span>Sign out</span>
      </button>
    </header>
    <main class="flex-1 p-6 sm:p-10 max-w-4xl w-full mx-auto">
      <div v-if="!gateReady" class="py-12 text-center text-sm text-muted-foreground">
        Checking onboarding status...
      </div>
      <slot v-else />
    </main>
  </div>

  <!-- Full Merchant Dashboard Shell -->
  <div v-else class="min-h-screen flex bg-background text-foreground">
    <!-- Desktop Sidebar matching kasway-v2 hairline grid aesthetic -->
    <aside class="hidden md:flex w-64 shrink-0 flex-col border-r border-border bg-background/80 backdrop-blur-xl">
      <div class="flex h-16 items-center gap-3 border-b border-border px-5">
        <Link href="/" class="flex items-center gap-2.5">
          <IconKasway class="size-8" />
          <span class="text-sm uppercase tracking-widest text-foreground/90">Kasway</span>
        </Link>
      </div>

      <div v-if="stores.length > 0" class="border-b border-border p-4">
        <label class="block text-[10px] uppercase tracking-widest text-muted-foreground mb-2">
          Active Store
        </label>
        <select
          :value="activeStoreId"
          class="w-full rounded-full border border-border bg-background/80 px-4 py-2 text-xs text-foreground focus:border-primary focus:outline-none"
          @change="onStoreChange"
        >
          <option v-for="store in stores" :key="store.public_id || store.id" :value="String(store.public_id || store.id)">
            {{ store.name || store.slug || store.public_id || store.id }}
          </option>
        </select>
      </div>

      <nav class="flex-1 overflow-y-auto py-3">
        <Link
          v-for="item in navItems"
          :key="item.href"
          :href="item.href"
          class="flex items-center gap-3 border-l-2 px-5 py-2.5 text-sm transition-colors"
          :class="
            currentPath === item.href
              ? 'border-primary bg-primary/10 text-primary'
              : 'border-transparent text-muted-foreground hover:bg-accent/50 hover:text-foreground'
          "
        >
          <component :is="item.icon" class="size-4 shrink-0" />
          <span>{{ item.label }}</span>
        </Link>
      </nav>

      <div class="border-t border-border p-4 space-y-3">
        <div v-if="currentUser" class="truncate text-xs text-muted-foreground px-1">
          {{ currentUser.email || currentUser.name }}
        </div>
        <button
          type="button"
          class="flex w-full items-center justify-center gap-2 rounded-full border border-border px-4 py-2 text-xs uppercase tracking-wider text-muted-foreground transition hover:bg-accent hover:text-foreground"
          @click="logout"
        >
          <LogOutIcon class="size-3.5" />
          <span>Sign out</span>
        </button>
      </div>
    </aside>

    <!-- Main column -->
    <div class="flex min-w-0 flex-1 flex-col">
      <header class="sticky top-0 z-30 flex h-16 items-center justify-between border-b border-border bg-background/70 px-4 sm:px-8 backdrop-blur-xl">
        <div class="flex items-center gap-3">
          <button
            type="button"
            class="md:hidden inline-flex size-9 items-center justify-center rounded-full border border-border hover:bg-accent"
            aria-label="Toggle navigation"
            @click="mobileOpen = !mobileOpen"
          >
            <XIcon v-if="mobileOpen" class="size-4" />
            <MenuIcon v-else class="size-4" />
          </button>
          <div>
            <p class="text-[10px] uppercase tracking-widest text-primary">Merchant Console</p>
            <h1 class="text-base font-medium tracking-tight">{{ props.title || "Dashboard" }}</h1>
          </div>
        </div>
        <div class="flex items-center gap-5 text-xs uppercase tracking-wider">
          <a
            href="https://docs.kasway.xyz/en/getting-started/introduction"
            class="hidden sm:inline text-muted-foreground transition hover:text-foreground"
          >
            Docs
          </a>
          <a
            href="https://api-sandbox.kasway.xyz/docs"
            class="hidden sm:inline text-muted-foreground transition hover:text-foreground"
          >
            API Reference
          </a>
        </div>
      </header>

      <!-- Mobile drawer -->
      <div v-if="mobileOpen" class="md:hidden border-b border-border bg-background/95 backdrop-blur-xl p-3 space-y-1">
        <div v-if="stores.length > 0" class="mb-3 px-1">
          <select
            :value="activeStoreId"
            class="w-full rounded-full border border-border bg-background px-4 py-2 text-xs"
            @change="onStoreChange"
          >
            <option v-for="store in stores" :key="store.public_id || store.id" :value="String(store.public_id || store.id)">
              {{ store.name || store.slug || store.public_id || store.id }}
            </option>
          </select>
        </div>
        <Link
          v-for="item in navItems"
          :key="item.href"
          :href="item.href"
          class="flex items-center gap-3 border-l-2 px-4 py-2.5 text-sm"
          :class="
            currentPath === item.href
              ? 'border-primary bg-primary/10 text-primary'
              : 'border-transparent text-muted-foreground hover:bg-accent/50 hover:text-foreground'
          "
          @click="mobileOpen = false"
        >
          <component :is="item.icon" class="size-4" />
          <span>{{ item.label }}</span>
        </Link>
        <button
          type="button"
          class="mt-2 flex w-full items-center justify-center gap-2 rounded-full border border-border px-4 py-2 text-xs uppercase tracking-wider text-muted-foreground"
          @click="logout"
        >
          <LogOutIcon class="size-3.5" />
          <span>Sign out</span>
        </button>
      </div>

      <main class="flex-1 p-4 sm:p-8 max-w-6xl w-full mx-auto">
        <div v-if="!gateReady" class="py-16 text-center text-sm text-muted-foreground">
          Checking onboarding status...
        </div>
        <slot v-else />
      </main>
    </div>
  </div>
</template>
