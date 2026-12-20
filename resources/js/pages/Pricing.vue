<script setup lang="ts">
import { Head } from "@inertiajs/vue3";
import { CheckIcon } from "lucide-vue-next";
import LandingLabel from "@/components/LandingLabel.vue";
import LandingLinkButton from "@/components/LandingLinkButton.vue";
import LandingPageHeader from "@/components/LandingPageHeader.vue";
import LandingSection from "@/components/LandingSection.vue";
import LandingLayout from "@/layouts/LandingLayout.vue";

const included = [
  "Hosted checkout & payment links",
  "Point of Sale terminals",
  "Non-custodial settlement",
  "Real-time dashboard & analytics",
  "Webhooks & reconciliation exports",
  "Unlimited team members",
  "Testnet 10 & Mainnet access",
  "No setup fees or monthly minimums",
];

const faqs = [
  {
    q: "How is the fee calculated?",
    a: "A flat 2% of the settled invoice amount — charged only on successful payments, with zero monthly fee.",
  },
  {
    q: "Do you ever hold my funds?",
    a: "No. Kasway is non-custodial — payments settle directly to your covenant terms on-chain. We never take custody.",
  },
  {
    q: "Are there any hidden fees?",
    a: "No. There are no setup fees, monthly minimums, or chargeback fees. You only pay 2% per settled invoice.",
  },
  {
    q: "Which networks are supported?",
    a: "Kaspa Testnet 10 for development and Mainnet for production. Both share the same API and pricing.",
  },
];
</script>

<template>
  <Head>
    <title>Pricing | Kasway</title>
    <meta
      name="description"
      content="One simple, transparent 2% fee per settled invoice. No tiers, no setup fees, no monthly minimums."
    />
  </Head>
  <LandingLayout>
    <LandingPageHeader
      title="One simple, transparent fee"
      subtitle="No tiers, no setup fees, no monthly minimums. You only pay when you get paid."
    />

    <LandingSection class="border-t grid grid-cols-1 md:grid-cols-2">
      <div class="p-8 md:p-12 flex flex-col justify-center gap-6 md:border-r border-b md:border-b-0">
        <LandingLabel>Per settled invoice</LandingLabel>
        <div class="flex items-end gap-3 flex-wrap">
          <div class="text-5xl md:text-7xl leading-none text-foreground">2%</div>
          <div class="text-xl md:text-3xl text-muted-foreground pb-1">flat</div>
        </div>
        <p class="text-muted-foreground leading-relaxed max-w-md">
          Charged only on successful payments. Enforced directly in the covenant with zero hidden custodial markup.
        </p>
        <div class="flex flex-wrap items-center gap-3 mt-2">
          <LandingLinkButton href="/access">Get started</LandingLinkButton>
          <LandingLinkButton href="/developer" variant="outline">View the API</LandingLinkButton>
        </div>
      </div>

      <div class="p-8 md:p-12 flex flex-col gap-5">
        <LandingLabel>Everything included</LandingLabel>
        <div class="grid grid-cols-1 gap-3">
          <div v-for="item in included" :key="item" class="flex items-start gap-3">
            <CheckIcon class="size-4 text-primary shrink-0 mt-1" />
            <span class="text-foreground/80">{{ item }}</span>
          </div>
        </div>
      </div>
    </LandingSection>

    <LandingSection class="border-y">
      <div class="px-4 md:px-8 py-12">
        <div class="text-2xl md:text-3xl leading-snug mb-10 text-foreground">
          Frequently asked questions
        </div>
        <div class="grid grid-cols-1 md:grid-cols-2 gap-x-12 gap-y-10">
          <div v-for="faq in faqs" :key="faq.q" class="flex flex-col gap-2">
            <div class="text-lg text-foreground">{{ faq.q }}</div>
            <p class="text-muted-foreground leading-relaxed">{{ faq.a }}</p>
          </div>
        </div>
      </div>
    </LandingSection>
  </LandingLayout>
</template>
