<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { Link, usePage } from "@inertiajs/vue3";
import { MenuIcon, XIcon } from "lucide-vue-next";
import IconKasway from "@/components/IconKasway.vue";
import LandingSection from "@/components/LandingSection.vue";

const year = new Date().getFullYear();
const page = usePage();
const currentPath = computed(() => (page.url || "/").split("?")[0]);

const scrolled = ref(false);
const mobileOpen = ref(false);

const shapePath =
  "M 0 0 L 1 0 L 0.957 0.86 Q 0.95 1 0.94 1 L 0.06 1 Q 0.05 1 0.043 0.86 L 0 0 Z";

const barRef = ref<HTMLElement | null>(null);
const barW = ref(1152);
const barH = ref(72);
let ro: ResizeObserver | null = null;

const mx = ref(576);
const my = ref(36);
const tmx = ref(576);
const tmy = ref(36);
let raf = 0;

const strokePath = computed(() => {
  const w = barW.value;
  const h = barH.value;
  const x = (f: number) => (f * w).toFixed(2);
  const y = (f: number) => (f * h).toFixed(2);
  return `M ${x(1)} ${y(0)} L ${x(0.957)} ${y(0.86)} Q ${x(0.95)} ${y(1)} ${x(0.94)} ${y(1)} L ${x(0.06)} ${y(1)} Q ${x(0.05)} ${y(1)} ${x(0.043)} ${y(0.86)} L ${x(0)} ${y(0)}`;
});

const measure = () => {
  if (!barRef.value) return;
  barW.value = barRef.value.clientWidth;
  barH.value = barRef.value.clientHeight;
  restGlow();
};

const restGlow = () => {
  const bar = barRef.value;
  if (!bar) return;
  const barRect = bar.getBoundingClientRect();
  const active = bar.querySelector("[data-active='true']") as HTMLElement | null;
  if (active) {
    const r = active.getBoundingClientRect();
    tmx.value = r.left + r.width / 2 - barRect.left;
    tmy.value = r.top + r.height / 2 - barRect.top;
  } else {
    tmx.value = bar.clientWidth / 2;
    tmy.value = bar.clientHeight / 2;
  }
};

const animateGlow = () => {
  mx.value += (tmx.value - mx.value) * 0.15;
  my.value += (tmy.value - my.value) * 0.15;
  raf = requestAnimationFrame(animateGlow);
};

const onMove = (e: MouseEvent) => {
  if (!barRef.value) return;
  const rect = barRef.value.getBoundingClientRect();
  tmx.value = e.clientX - rect.left;
  tmy.value = e.clientY - rect.top;
};

const onScroll = () => {
  scrolled.value = window.scrollY > 10;
};

const leftLinks = [
  { href: "/products", label: "Products" },
  { href: "/developer", label: "Developers" },
  { href: "/pricing", label: "Pricing" },
];

const rightLinks = [
  { href: "/resources", label: "Resources" },
  { href: "/#waitlist", label: "Join Waitlist" },
  { href: "/community", label: "Community" },
];

const footerColumns = [
  {
    title: "Products",
    links: [
      { label: "Checkout", href: "/products/checkout" },
      { label: "Point of Sale", href: "/products/pos" },
      { label: "Payment Links", href: "/products/payment-links" },
      { label: "KPR-1 Wallet", href: "/products/kpr1-wallet" },
    ],
  },
  {
    title: "Developers",
    links: [
      { label: "Documentation", href: "https://docs.kasway.xyz/en/getting-started/introduction", external: true },
      { label: "API Reference", href: "/api-reference", external: true },
    ],
  },
  {
    title: "Company",
    links: [
      { label: "Pricing", href: "/pricing" },
      { label: "Resources", href: "/resources" },
      { label: "Blog", href: "/blog" },
    ],
  },
];

onMounted(() => {
  onScroll();
  measure();
  window.addEventListener("scroll", onScroll, { passive: true });
  ro = new ResizeObserver(measure);
  if (barRef.value) ro.observe(barRef.value);
  raf = requestAnimationFrame(animateGlow);
});

onBeforeUnmount(() => {
  window.removeEventListener("scroll", onScroll);
  ro?.disconnect();
  cancelAnimationFrame(raf);
});
</script>

<template>
  <div class="min-h-screen flex flex-col bg-background text-foreground">
    <!-- Fixed inverted-trapezoid glass navbar from kasway-v2 -->
    <div class="fixed top-0 inset-x-0 z-50">
      <svg width="0" height="0" class="absolute" aria-hidden="true">
        <defs>
          <clipPath id="nav-shape" clipPathUnits="objectBoundingBox">
            <path :d="shapePath" />
          </clipPath>
        </defs>
      </svg>

      <div
        ref="barRef"
        class="relative max-w-6xl mx-auto hidden md:block"
        @mousemove="onMove"
        @mouseleave="restGlow"
      >
        <div
          class="absolute inset-0 transition-all duration-300 [clip-path:url(#nav-shape)] bg-background/60 backdrop-blur-xl drop-shadow-lg"
        />
        <svg
          class="absolute inset-0 w-full h-full pointer-events-none"
          :viewBox="`0 0 ${barW} ${barH}`"
          aria-hidden="true"
        >
          <path
            :d="strokePath"
            fill="none"
            stroke="var(--border)"
            stroke-width="1"
            stroke-linejoin="round"
            stroke-linecap="round"
            vector-effect="non-scaling-stroke"
          />
        </svg>
        <svg
          class="absolute inset-0 w-full h-full pointer-events-none"
          :viewBox="`0 0 ${barW} ${barH}`"
          aria-hidden="true"
        >
          <defs>
            <radialGradient id="nav-glow" gradientUnits="userSpaceOnUse" :cx="mx" :cy="my" r="140">
              <stop offset="0%" stop-color="var(--primary)" stop-opacity="1" />
              <stop offset="45%" stop-color="var(--primary)" stop-opacity="0.6" />
              <stop offset="100%" stop-color="var(--primary)" stop-opacity="0" />
            </radialGradient>
          </defs>
          <path
            :d="strokePath"
            fill="none"
            stroke="url(#nav-glow)"
            stroke-width="2"
            stroke-linejoin="round"
            stroke-linecap="round"
            vector-effect="non-scaling-stroke"
          />
        </svg>

        <div class="relative grid grid-cols-12 gap-20 py-3 px-32">
          <div class="col-span-5 flex h-full justify-between items-center text-sm">
            <Link
              v-for="link in leftLinks"
              :key="link.href"
              :href="link.href"
              :data-active="currentPath === link.href"
              class="nav-link capitalize text-center"
              :class="currentPath === link.href ? 'text-primary opacity-100' : 'text-foreground/65 hover:text-foreground'"
            >
              {{ link.label }}
            </Link>
          </div>
          <div class="col-span-2 flex items-center justify-center">
            <Link href="/" :data-active="currentPath === '/'" class="flex items-center justify-center">
              <IconKasway class="size-12" />
            </Link>
          </div>
          <div class="col-span-5 flex h-full justify-between items-center text-sm">
            <Link
              v-for="link in rightLinks"
              :key="link.href"
              :href="link.href"
              :data-active="currentPath === link.href"
              class="nav-link capitalize text-center"
              :class="currentPath === link.href ? 'text-primary opacity-100' : 'text-foreground/65 hover:text-foreground'"
            >
              {{ link.label }}
            </Link>
          </div>
        </div>
      </div>

      <!-- Mobile bar -->
      <div class="md:hidden">
        <div
          class="flex items-center justify-between px-4 py-2 transition-all duration-300"
          :class="scrolled ? 'bg-background/70 backdrop-blur-xl border-b border-border' : 'bg-transparent'"
        >
          <Link href="/" class="flex items-center" @click="mobileOpen = false">
            <IconKasway class="size-9" />
          </Link>
          <button
            type="button"
            class="inline-flex size-10 items-center justify-center rounded-md hover:bg-accent"
            aria-label="Toggle menu"
            @click="mobileOpen = !mobileOpen"
          >
            <XIcon v-if="mobileOpen" class="size-6" />
            <MenuIcon v-else class="size-6" />
          </button>
        </div>
        <div
          v-if="mobileOpen"
          class="border-b border-border bg-background/95 backdrop-blur-xl px-4 py-4 flex flex-col gap-1"
        >
          <Link
            v-for="link in [...leftLinks, ...rightLinks]"
            :key="link.href"
            :href="link.href"
            class="rounded-md px-3 py-2.5 text-base opacity-75 hover:bg-accent hover:opacity-100"
            @click="mobileOpen = false"
          >
            {{ link.label }}
          </Link>
        </div>
      </div>
    </div>

    <main class="flex-1 pt-16 md:pt-0">
      <slot />
    </main>

    <LandingSection as="footer" class="border-t w-full">
      <div class="grid grid-cols-1 md:grid-cols-12 gap-8 p-6 md:p-12">
        <div class="col-span-12 md:col-span-4 flex flex-col gap-4">
          <Link href="/" class="flex items-center gap-2">
            <IconKasway class="size-9" />
          </Link>
          <p class="text-sm text-muted-foreground max-w-xs leading-relaxed">
            Payment infrastructure for the programmable money. Non-custodial, instant, and built on Kaspa.
          </p>
        </div>
        <div
          v-for="col in footerColumns"
          :key="col.title"
          class="col-span-6 md:col-span-2 flex flex-col gap-3"
        >
          <div class="text-sm font-medium">{{ col.title }}</div>
          <template v-for="link in col.links" :key="link.label">
            <a
              v-if="'external' in link && link.external"
              :href="link.href"
              class="text-sm text-muted-foreground hover:text-foreground transition-colors"
            >
              {{ link.label }}
            </a>
            <Link
              v-else
              :href="link.href"
              class="text-sm text-muted-foreground hover:text-foreground transition-colors"
            >
              {{ link.label }}
            </Link>
          </template>
        </div>
      </div>
      <div class="border-t px-6 md:px-12 py-6 flex flex-col sm:flex-row items-center justify-between gap-3">
        <div class="text-sm text-muted-foreground">&copy; {{ year }} Kasway. All rights reserved.</div>
        <div class="flex items-center gap-6 text-sm text-muted-foreground">
          <Link href="/terms" class="hover:text-foreground transition-colors">Terms</Link>
          <Link href="/privacy" class="hover:text-foreground transition-colors">Privacy</Link>
        </div>
      </div>
    </LandingSection>
  </div>
</template>

<style scoped>
.nav-link {
  transition: color 0.2s ease, opacity 0.2s ease;
}

.nav-link:hover {
  color: #fff;
  opacity: 1;
}
</style>
