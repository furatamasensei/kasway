<script setup lang="ts">
import { onMounted, ref } from "vue";
import { Head, Link } from "@inertiajs/vue3";
import {
  BlocksIcon,
  CodeIcon,
  LinkIcon,
  MailIcon,
  ShieldCheckIcon,
  WebhookIcon,
  ZapIcon,
} from "lucide-vue-next";
import LandingLabel from "@/components/LandingLabel.vue";
import LandingSection from "@/components/LandingSection.vue";
import LineWaves from "@/components/LineWaves.vue";
import LandingLayout from "@/layouts/LandingLayout.vue";

const features = [
  {
    icon: CodeIcon,
    title: "API-first",
    description:
      "Invoices, payment links, and subscriptions over a clean REST API — the same rail the dashboard runs on.",
  },
  {
    icon: WebhookIcon,
    title: "Signed webhooks",
    description:
      "Every payment outcome delivered as a signed event, with delivery inspection and safe replay built in.",
  },
  {
    icon: ShieldCheckIcon,
    title: "Scoped & signed",
    description:
      "Scoped API keys for every integration; every charge is a verified KPR-1 payment intent.",
  },
  {
    icon: ZapIcon,
    title: "Instant settlement",
    description:
      "1-second finality on Kaspa — funds settle the moment a payment confirms, with zero custody in between.",
  },
  {
    icon: LinkIcon,
    title: "Programmable money",
    description:
      "Issue payment links, checkouts, and recurring subscriptions from the dashboard or the API.",
  },
  {
    icon: BlocksIcon,
    title: "Composable workflows",
    description:
      "Chain quote, charge, confirm, and reconcile into a single automated end-to-end flow.",
  },
];

const sdks = [
  { name: "TypeScript", install: "npm install kasway-sdk" },
  { name: "Rust", install: "cargo add kasway-sdk" },
  { name: "Go", install: "go get github.com/furatamasensei/kasway/sdk/go@v0.1.0" },
  { name: "Dart / Flutter", install: "dart pub add kasway_sdk" },
];

const email = ref("");
const metalGrid = ref<HTMLElement | null>(null);
const heroVideo = ref<HTMLVideoElement | null>(null);

onMounted(() => {
  const el = heroVideo.value;
  if (!el) return;
  el.muted = true;
  const tryPlay = () => {
    el.play().catch(() => {
      requestAnimationFrame(() => el.play().catch(() => {}));
    });
  };
  if (el.readyState >= 2) tryPlay();
  else el.addEventListener("loadeddata", tryPlay, { once: true });
});

function onMetalMove(e: MouseEvent) {
  const el = metalGrid.value;
  if (!el) return;
  const rect = el.getBoundingClientRect();
  el.style.setProperty("--mx", `${e.clientX - rect.left}px`);
}
</script>

<template>
  <Head>
    <title>Kasway | Payment Infrastructure for the Programmable Money</title>
    <meta
      name="description"
      content="Payment infrastructure for the programmable money. Non-custodial, instant, and built on Kaspa."
    />
  </Head>

  <LandingLayout>
    <!-- Hero with looping gradient video matching kasway-v2 -->
    <div class="flex flex-col items-center justify-center min-h-[520px] md:h-[700px] relative px-4 pt-12 md:pt-20 overflow-hidden">
      <div class="max-w-4xl flex flex-col gap-8 text-center relative z-10">
        <h1 class="text-3xl md:text-6xl leading-snug tracking-tight">
          Payment Infrastructure<br />
          for the <span class="text-primary">Programmable Money</span>
        </h1>
        <div id="waitlist" class="w-full max-w-xl mx-auto scroll-mt-28">
          <div class="relative w-full">
            <input
              v-model="email"
              type="email"
              placeholder="Your email address"
              class="w-full rounded-full border border-border bg-background/80 px-6 py-4 pr-44 text-sm backdrop-blur-md focus:border-primary focus:outline-none"
            />
            <div class="absolute right-2 inset-y-0 flex items-center">
              <Link
                href="/access"
                class="inline-flex items-center gap-2 rounded-full bg-primary px-5 py-2.5 text-sm font-medium text-primary-foreground transition hover:opacity-90"
              >
                <MailIcon class="size-4" />
                Join Waitlist
              </Link>
            </div>
          </div>
        </div>
      </div>

      <video
        ref="heroVideo"
        autoplay
        muted
        loop
        playsinline
        preload="auto"
        poster="/videos/gradientbg-poster.jpg"
        class="absolute inset-0 w-full h-full object-cover pointer-events-none select-none z-0 opacity-30"
        style="mask-image: linear-gradient(to top, black, transparent 50%); -webkit-mask-image: linear-gradient(to top, black, transparent 50%);"
      >
        <source src="/videos/gradientbg.mp4" type="video/mp4" />
      </video>
    </div>

    <!-- Bento showcase section matching kasway-v2 -->
    <LandingSection class="border-b p-6 pt-0">
      <div class="pt-28 md:pt-40">
        <p class="text-2xl md:text-4xl leading-snug">
          Ready made solution for everyday use.<br />
          <span class="text-muted-foreground">
            Designed to scale with your business, providing the tools and support you need to succeed in the digital,
            provable economy.
          </span>
        </p>
      </div>

      <div class="pt-8 grid grid-cols-1 md:grid-cols-12 gap-4">
        <div class="col-span-1 md:col-span-8 min-h-[300px] md:h-[420px] bg-input/30 border border-border/40 p-8 flex flex-col justify-between">
          <LandingLabel tone="primary">Checkout</LandingLabel>
          <div>
            <h3 class="text-2xl md:text-3xl font-medium text-foreground">Signed, single-use KPR-1 intents</h3>
            <p class="mt-2 max-w-lg text-sm text-muted-foreground">
              Every invoice compiles to a canonical covenant script verified locally by the customer's wallet before funds move.
            </p>
          </div>
        </div>
        <div class="col-span-1 md:col-span-4 min-h-[300px] md:h-[420px] bg-input/30 border border-border/40 p-8 flex flex-col justify-between">
          <LandingLabel>Webhooks</LandingLabel>
          <div>
            <h3 class="text-2xl font-medium text-foreground">HMAC-SHA256 signed events</h3>
            <p class="mt-2 text-sm text-muted-foreground">Inspect deliveries and replay missed notifications safely.</p>
          </div>
        </div>
        <div
          v-for="sdk in sdks.slice(0, 3)"
          :key="sdk.name"
          class="col-span-1 md:col-span-4 min-h-[180px] bg-input/30 border border-border/40 p-6 flex flex-col justify-between"
        >
          <LandingLabel>{{ sdk.name }} SDK</LandingLabel>
          <code class="text-sm text-primary break-all">{{ sdk.install }}</code>
        </div>
        <div class="col-span-1 md:col-span-12 bg-input/30 border border-border/40 p-6 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
          <div>
            <LandingLabel>{{ sdks[3].name }} SDK</LandingLabel>
            <code class="mt-1 block text-sm text-primary">{{ sdks[3].install }}</code>
          </div>
          <div class="flex gap-3">
            <a
              href="https://docs.kasway.xyz/en/getting-started/introduction"
              class="inline-flex h-10 items-center rounded-md bg-primary px-5 text-sm font-medium text-primary-foreground hover:opacity-90"
            >
              Read Docs
            </a>
            <a
              href="/api-reference"
              class="inline-flex h-10 items-center rounded-md border border-border px-5 text-sm font-medium hover:bg-accent"
            >
              API Reference
            </a>
          </div>
        </div>
      </div>
    </LandingSection>

    <!-- 3-stat metal-lines band matching kasway-v2 -->
    <LandingSection>
      <div class="pt-20 pb-20 px-4 md:px-0">
        <div class="max-w-3xl mx-auto text-center text-3xl md:text-5xl leading-snug">
          The go-to solution for the programmable money ecosystem
        </div>
        <div
          ref="metalGrid"
          class="metal-lines border-y grid grid-cols-1 sm:grid-cols-3 gap-8 sm:gap-4 py-12 md:py-20 mt-12 md:mt-20"
          @mousemove="onMetalMove"
        >
          <div class="text-center px-4 md:px-16 text-foreground/75 hover:text-foreground transition-colors duration-300">
            <div class="text-4xl md:text-5xl text-foreground">2%</div>
            <div class="text-base mt-3 text-muted-foreground">Transparent flat fee per settled invoice, no hidden custodial markup</div>
          </div>
          <div class="text-center px-4 md:px-16 text-foreground/75 hover:text-foreground transition-colors duration-300">
            <div class="text-4xl md:text-5xl text-foreground">1s</div>
            <div class="text-base mt-3 text-muted-foreground">Lightning speed, instant finality</div>
          </div>
          <div class="text-center px-4 md:px-16 text-foreground/75 hover:text-foreground transition-colors duration-300">
            <div class="text-4xl md:text-5xl text-foreground">0</div>
            <div class="text-base mt-3 text-muted-foreground">Custody, we never hold your money</div>
          </div>
        </div>
        <div style="width: 100%; height: 500px; position: relative">
          <LineWaves
            :speed="0.3"
            :inner-line-count="32"
            :outer-line-count="36"
            :warp-intensity="1"
            :rotation="-45"
            :edge-fade-width="0"
            :color-cycle-speed="1"
            :brightness="0.2"
            color1="#62aa8b"
            color2="#9cd8bd"
            color3="#4a8970"
            :enable-mouse-interaction="true"
            :mouse-influence="2"
          />
        </div>
      </div>
    </LandingSection>

    <!-- Sharp-bordered developer feature grid matching kasway-v2 -->
    <LandingSection class="border-t p-6 pt-0">
      <div class="pt-28 md:pt-40">
        <LandingLabel tone="primary" class="mb-6">The developer layer</LandingLabel>
        <p class="text-2xl md:text-4xl leading-snug">
          Everything on the rail is an API.<br />
          <span class="text-muted-foreground">
            Invoices, payment links, subscriptions, and signed webhooks — the same rail the dashboard
            runs on, exposed as a clean REST API with scoped keys and verified settlement.
          </span>
        </p>
      </div>

      <div class="pt-12 md:pt-20">
        <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 border-t border-l">
          <div
            v-for="feature in features"
            :key="feature.title"
            class="group p-5 md:p-8 flex flex-col gap-3 min-h-[240px] border-r border-b hover:bg-input/30 transition-colors"
          >
            <component :is="feature.icon" class="size-6 text-primary" />
            <div class="text-xl text-foreground">{{ feature.title }}</div>
            <p class="text-muted-foreground text-sm leading-relaxed">{{ feature.description }}</p>
          </div>
        </div>
      </div>
    </LandingSection>
  </LandingLayout>
</template>

<style scoped>
.metal-lines {
  --mx: 50%;
  position: relative;
}

.metal-lines::before,
.metal-lines::after {
  content: "";
  position: absolute;
  left: -2px;
  right: -2px;
  height: 2px;
  pointer-events: none;
  opacity: 0;
  transition: opacity 0.4s ease;
  background: radial-gradient(
    260px 2px at var(--mx) 50%,
    var(--primary),
    color-mix(in oklch, var(--primary) 60%, transparent) 45%,
    transparent 80%
  );
}

.metal-lines::before {
  top: -1px;
}

.metal-lines::after {
  bottom: -1px;
}

.metal-lines:hover::before,
.metal-lines:hover::after {
  opacity: 1;
}
</style>
