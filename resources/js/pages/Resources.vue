<script setup lang="ts">
import { Head } from "@inertiajs/vue3";
import {
  BookOpenIcon,
  FileTextIcon,
  GraduationCapIcon,
  LifeBuoyIcon,
  MessagesSquareIcon,
  NewspaperIcon,
} from "lucide-vue-next";
import LandingCta from "@/components/LandingCta.vue";
import LandingFeatureCard from "@/components/LandingFeatureCard.vue";
import LandingLinkButton from "@/components/LandingLinkButton.vue";
import LandingPageHeader from "@/components/LandingPageHeader.vue";
import LandingSection from "@/components/LandingSection.vue";
import LandingLayout from "@/layouts/LandingLayout.vue";

const resources = [
  {
    icon: BookOpenIcon,
    title: "Documentation",
    description: "API reference, SDK guides, and the KPR-1 protocol spec.",
    href: "https://docs.kasway.xyz/en/getting-started/introduction",
    external: true,
  },
  {
    icon: GraduationCapIcon,
    title: "Quickstart",
    description: "From sign-up to your first verified payment in five minutes.",
    href: "https://docs.kasway.xyz/en/getting-started/tutorial",
    external: true,
  },
  {
    icon: FileTextIcon,
    title: "Guides",
    description: "Step-by-step recipes for checkout, POS, and webhooks.",
    href: "https://docs.kasway.xyz/en/payments/kpr1-payment-flow",
    external: true,
  },
  {
    icon: NewspaperIcon,
    title: "Blog",
    description: "Product updates, deep dives, and the story behind the rail.",
    href: "/blog",
  },
  {
    icon: MessagesSquareIcon,
    title: "Community",
    description: "Build alongside other merchants and developers.",
    href: "/community",
  },
  {
    icon: LifeBuoyIcon,
    title: "Support",
    description: "Reach the team when you need a hand.",
    href: "/support",
  },
];
</script>

<template>
  <Head>
    <title>Resources | Kasway</title>
    <meta
      name="description"
      content="Documentation, quickstarts, guides, blog, and community resources for Kasway."
    />
  </Head>
  <LandingLayout>
    <LandingPageHeader
      title="Everything you need to build and ship"
      subtitle="Documentation, guides, and a community to get you from idea to your first verified payment — and beyond."
    />

    <LandingSection class="border-t">
      <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3">
        <LandingFeatureCard
          v-for="(resource, i) in resources"
          :key="resource.title"
          :icon="resource.icon"
          :title="resource.title"
          :description="resource.description"
          :href="resource.href"
          arrow
          class="min-h-[200px] border-b"
          :class="[
            i % 3 !== 2 ? 'lg:border-r' : '',
            i % 2 === 0 ? 'md:border-r lg:border-r' : 'md:border-r-0',
          ]"
        />
      </div>
    </LandingSection>

    <LandingCta>
      Ready to start accepting <span class="text-primary">programmable money</span>?
      <template #actions>
        <LandingLinkButton href="/access">Get started</LandingLinkButton>
        <LandingLinkButton href="/pricing" variant="outline">See pricing</LandingLinkButton>
      </template>
    </LandingCta>
  </LandingLayout>
</template>
