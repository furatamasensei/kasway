<script setup lang="ts">
import { Head } from "@inertiajs/vue3";
import { BookOpenIcon, KeyRoundIcon, ShieldCheckIcon, WebhookIcon } from "lucide-vue-next";
import LandingFeatureCard from "@/components/LandingFeatureCard.vue";
import LandingLinkButton from "@/components/LandingLinkButton.vue";
import LandingPageHeader from "@/components/LandingPageHeader.vue";
import LandingSection from "@/components/LandingSection.vue";
import LandingLayout from "@/layouts/LandingLayout.vue";

const features = [
  {
    icon: BookOpenIcon,
    title: "REST API",
    description: "Invoices, payment links, stores, webhooks, and market data over a plain HTTP API.",
  },
  {
    icon: WebhookIcon,
    title: "Webhooks",
    description: "Signed delivery for settlement, reconciliation, and payment lifecycle events.",
  },
  {
    icon: ShieldCheckIcon,
    title: "KPR-1 verification",
    description: "Every request is a signed intent, verified for hash, network, expiry, and script.",
  },
  {
    icon: KeyRoundIcon,
    title: "Scoped API keys",
    description: "Issue and rotate store-scoped keys from the dashboard developer tools.",
  },
];
</script>

<template>
  <Head>
    <title>Developers | Kasway</title>
    <meta
      name="description"
      content="Signed payment intents, REST API, official SDKs, and webhooks for non-custodial Kaspa payments."
    />
  </Head>
  <LandingLayout>
    <LandingPageHeader
      title="Payments that are programmable end to end"
      subtitle="Signed payment intents, a REST API, and webhooks. Integrate the non-custodial Kaspa rail with a few HTTP calls."
    >
      <template #actions>
        <LandingLinkButton href="/access">Get API keys</LandingLinkButton>
        <LandingLinkButton href="https://docs.kasway.xyz/en/getting-started/introduction" variant="outline" external>
          Read the docs
        </LandingLinkButton>
        <LandingLinkButton href="/api-reference" variant="outline" external>
          API Reference
        </LandingLinkButton>
      </template>
    </LandingPageHeader>

    <LandingSection class="border-t">
      <div class="grid grid-cols-1 md:grid-cols-2">
        <LandingFeatureCard
          v-for="(feature, i) in features"
          :key="feature.title"
          :icon="feature.icon"
          :title="feature.title"
          :description="feature.description"
          :class="[i % 2 === 0 ? 'md:border-r' : '', i < features.length - 2 ? 'border-b' : '']"
        />
      </div>
    </LandingSection>
  </LandingLayout>
</template>
