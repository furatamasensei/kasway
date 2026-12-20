<script setup lang="ts">
import { Head, Link } from "@inertiajs/vue3";
import {
  ArrowRightIcon,
  ArrowUpRightIcon,
  LinkIcon,
  ScanLineIcon,
  StoreIcon,
  WalletIcon,
} from "lucide-vue-next";
import LandingCta from "@/components/LandingCta.vue";
import LandingLinkButton from "@/components/LandingLinkButton.vue";
import LandingPageHeader from "@/components/LandingPageHeader.vue";
import LandingSection from "@/components/LandingSection.vue";
import LandingLayout from "@/layouts/LandingLayout.vue";

const products = [
  {
    icon: ScanLineIcon,
    name: "Checkout",
    href: "/products/checkout",
    tagline: "Hosted checkout that settles to you",
    description:
      "A drop-in, hosted checkout backed by signed KPR-1 payment requests. Customers pay from any KPR-1 wallet and funds settle directly to your address — no custody, no chargebacks.",
    points: ["Hosted & embeddable", "Signed payment intents", "Instant on-chain finality"],
  },
  {
    icon: StoreIcon,
    name: "Point of Sale",
    href: "/products/pos",
    tagline: "In-person commerce in one screen",
    description:
      "A complete POS for physical retail. Browse the catalog, build a cart, and collect payment by QR — all from a single, fast interface built for the counter.",
    points: ["Catalog & cart", "QR at the counter", "Real-time confirmation"],
  },
  {
    icon: LinkIcon,
    name: "Payment Links",
    href: "/products/payment-links",
    tagline: "Get paid with a link",
    description:
      "Generate a shareable link or QR code for any amount and get paid without writing a single line of code. Perfect for invoices, social selling, and one-off charges.",
    points: ["No integration needed", "Share anywhere", "Reusable or one-time"],
  },
  {
    icon: WalletIcon,
    name: "KPR-1 Wallet",
    href: "/products/kpr1-wallet",
    tagline: "Wallets that verify before they sign",
    description:
      "Non-custodial mobile and extension wallets that parse and verify every payment request — hash, network, expiry, and script — before a signature is ever produced.",
    points: ["Mobile & extension", "Self-custodial keys", "Verifies every request"],
  },
];
</script>

<template>
  <Head>
    <title>Products | Kasway</title>
    <meta
      name="description"
      content="Checkout, point of sale, payment links, and KPR-1 wallets sharing the same non-custodial Kaspa rail."
    />
  </Head>
  <LandingLayout>
    <LandingPageHeader
      title="A complete commerce stack on Kaspa"
      subtitle="Checkout, point of sale, payment links, and wallets — each sharing the same non-custodial rail that settles straight to you."
    >
      <template #actions>
        <LandingLinkButton href="/access">Get started</LandingLinkButton>
        <LandingLinkButton href="/pricing" variant="outline">View pricing</LandingLinkButton>
      </template>
    </LandingPageHeader>

    <LandingSection class="border-t">
      <div
        v-for="(product, i) in products"
        :key="product.name"
        :class="i < products.length - 1 ? 'border-b' : ''"
      >
        <Link
          :href="product.href"
          class="group grid grid-cols-1 md:grid-cols-12 gap-8 px-4 md:px-8 py-12 md:py-16 transition-colors hover:bg-input/20"
        >
          <div class="md:col-span-5 flex flex-col gap-4">
            <div class="flex items-center gap-3">
              <div class="flex items-center justify-center size-11 rounded-full border">
                <component :is="product.icon" class="size-5 text-primary" />
              </div>
              <div class="text-2xl text-foreground">{{ product.name }}</div>
              <ArrowUpRightIcon
                class="size-5 text-muted-foreground opacity-0 -translate-x-1 group-hover:opacity-100 group-hover:translate-x-0 transition-all"
              />
            </div>
            <div class="text-xl text-muted-foreground">{{ product.tagline }}</div>
          </div>
          <div class="md:col-span-7 flex flex-col gap-6">
            <p class="text-lg leading-relaxed text-foreground/80">{{ product.description }}</p>
            <div class="flex flex-wrap gap-2">
              <span
                v-for="point in product.points"
                :key="point"
                class="text-sm rounded-full border px-4 py-1.5 text-muted-foreground"
              >
                {{ point }}
              </span>
            </div>
          </div>
        </Link>
      </div>
    </LandingSection>

    <LandingCta>
      One rail behind every product.
      <span class="text-muted-foreground">Start accepting in minutes.</span>
      <template #actions>
        <LandingLinkButton href="/access">
          Get started
          <ArrowRightIcon class="size-4" />
        </LandingLinkButton>
      </template>
    </LandingCta>
  </LandingLayout>
</template>
