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
  WrenchIcon,
  XIcon,
} from "lucide-vue-next";
import IconKasway from "@/components/IconKasway.vue";
import { useKaswayApi } from "@/composables/useKaswayApi";

const props = defineProps<{
  title?: string;
}>();

const page = usePage();
const currentPath = computed(() => (page.url || "/dashboard").split("?")[0]);
const mobileOpen = ref(false);

const {
  activeStoreId,
  stores,
  currentUser,
  isAuthenticated,
  setActiveStoreId,
  loadContext,
  logout,
} = useKaswayApi();

const navItems = [
  { label: "Overview", href: "/dashboard", icon: LayoutDashboardIcon },
  { label: "Stores", href: "/dashboard/stores", icon: StoreIcon },
  { label: "Store Setup", href: "/dashboard/stores/setup", icon: WrenchIcon },
  { label: "Invoices", href: "/dashboard/invoices", icon: FileTextIcon },
  { label: "Payment Links", href: "/dashboard/payment-links", icon: LinkIcon },
  { label: "Subscriptions", href: "/dashboard/subscriptions", icon: RepeatIcon },
  { label: "API Keys", href: "/dashboard/api-keys", icon: KeyRoundIcon },
  { label: "Webhooks", href: "/dashboard/webhooks", icon: WebhookIcon },
  { label: "Regional Pricing", href: "/dashboard/regional-pricing", icon: GlobeIcon },
  { label: "Settings", href: "/dashboard/settings", icon: SettingsIcon },
];

function onStoreChange(event: Event) {
  const value = (event.target as HTMLSelectElement).value;
  setActiveStoreId(value);
}

onMounted(async () => {
  if (!isAuthenticated.value) {
    router.visit("/sign-in");
    return;
  }
  await loadContext();
});
</script>

<template>
  <div class="min-h-screen flex bg-background text-foreground">
    <!-- Desktop Sidebar -->
    <aside class="hidden md:flex w-64 shrink-0 flex-col border-r border-border bg-card/40">
      <div class="flex h-16 items-center gap-2.5 border-b border-border px-5">
        <Link href="/" class="flex items-center gap-2.5 font-semibold">
          <IconKasway class="size-7" />
          <span class="tracking-tight">Kasway</span>
        </Link>
      </div>

      <div v-if="stores.length > 0" class="border-b border-border p-4">
        <label class="block text-[11px] font-semibold uppercase tracking-wider text-muted-foreground mb-1.5">
          Active Store
        </label>
        <select
          :value="activeStoreId"
          class="w-full rounded-lg border border-border bg-background px-3 py-2 text-sm text-foreground focus:border-primary focus:outline-none"
          @change="onStoreChange"
        >
          <option v-for="store in stores" :key="store.id" :value="String(store.id)">
            {{ store.name || store.slug || store.id }}
          </option>
        </select>
      </div>

      <nav class="flex-1 overflow-y-auto p-3 space-y-1">
        <Link
          v-for="item in navItems"
          :key="item.href"
          :href="item.href"
          class="flex items-center gap-2.5 rounded-lg px-3 py-2 text-sm transition-colors"
          :class="
            currentPath === item.href
              ? 'bg-primary/15 font-medium text-primary'
              : 'text-muted-foreground hover:bg-accent hover:text-foreground'
          "
        >
          <component :is="item.icon" class="size-4 shrink-0" />
          <span>{{ item.label }}</span>
        </Link>
      </nav>

      <div class="border-t border-border p-4 space-y-2">
        <div v-if="currentUser" class="truncate text-xs text-muted-foreground">
          {{ currentUser.email || currentUser.name }}
        </div>
        <button
          type="button"
          class="flex w-full items-center gap-2 rounded-lg border border-border px-3 py-2 text-sm text-muted-foreground transition hover:bg-accent hover:text-foreground"
          @click="logout"
        >
          <LogOutIcon class="size-4" />
          <span>Sign out</span>
        </button>
      </div>
    </aside>

    <!-- Main column -->
    <div class="flex min-w-0 flex-1 flex-col">
      <header class="sticky top-0 z-30 flex h-16 items-center justify-between border-b border-border bg-background/90 px-4 sm:px-6 backdrop-blur">
        <div class="flex items-center gap-3">
          <button
            type="button"
            class="md:hidden inline-flex size-9 items-center justify-center rounded-md border border-border hover:bg-accent"
            aria-label="Toggle navigation"
            @click="mobileOpen = !mobileOpen"
          >
            <XIcon v-if="mobileOpen" class="size-5" />
            <MenuIcon v-else class="size-5" />
          </button>
          <h1 class="text-lg font-semibold tracking-tight">{{ props.title || "Dashboard" }}</h1>
        </div>
        <div class="flex items-center gap-3 text-sm">
          <a
            href="https://docs.kasway.xyz/en/getting-started/introduction"
            class="hidden sm:inline text-muted-foreground hover:text-foreground"
          >
            Docs
          </a>
          <a
            href="https://api-sandbox.kasway.xyz/docs"
            class="hidden sm:inline text-muted-foreground hover:text-foreground"
          >
            API Reference
          </a>
        </div>
      </header>

      <!-- Mobile drawer -->
      <div v-if="mobileOpen" class="md:hidden border-b border-border bg-card p-3 space-y-1">
        <div v-if="stores.length > 0" class="mb-3 px-1">
          <select
            :value="activeStoreId"
            class="w-full rounded-lg border border-border bg-background px-3 py-2 text-sm"
            @change="onStoreChange"
          >
            <option v-for="store in stores" :key="store.id" :value="String(store.id)">
              {{ store.name || store.slug || store.id }}
            </option>
          </select>
        </div>
        <Link
          v-for="item in navItems"
          :key="item.href"
          :href="item.href"
          class="flex items-center gap-2.5 rounded-lg px-3 py-2 text-sm"
          :class="
            currentPath === item.href
              ? 'bg-primary/15 font-medium text-primary'
              : 'text-muted-foreground hover:bg-accent hover:text-foreground'
          "
          @click="mobileOpen = false"
        >
          <component :is="item.icon" class="size-4" />
          <span>{{ item.label }}</span>
        </Link>
        <button
          type="button"
          class="mt-2 flex w-full items-center gap-2 rounded-lg border border-border px-3 py-2 text-sm text-muted-foreground"
          @click="logout"
        >
          <LogOutIcon class="size-4" />
          <span>Sign out</span>
        </button>
      </div>

      <main class="flex-1 p-4 sm:p-6 max-w-6xl w-full mx-auto">
        <slot />
      </main>
    </div>
  </div>
</template>
