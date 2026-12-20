<script setup lang="ts">
import { Head } from "@inertiajs/vue3";
import { GithubIcon, MessageCircleIcon, MessagesSquareIcon, TwitterIcon } from "lucide-vue-next";
import LandingCta from "@/components/LandingCta.vue";
import LandingFeatureCard from "@/components/LandingFeatureCard.vue";
import LandingLinkButton from "@/components/LandingLinkButton.vue";
import LandingPageHeader from "@/components/LandingPageHeader.vue";
import LandingSection from "@/components/LandingSection.vue";
import LandingLayout from "@/layouts/LandingLayout.vue";

const channels = [
  {
    icon: MessageCircleIcon,
    title: "Discord",
    description: "Chat with merchants and the Kasway team in real time — get help, share builds, shape the roadmap.",
    href: "/community",
  },
  {
    icon: GithubIcon,
    title: "GitHub",
    description: "Explore the SDK, open issues, and follow the KPR-1 protocol spec in the open.",
    href: "https://github.com/furatamasensei/kasway",
    external: true,
  },
  {
    icon: TwitterIcon,
    title: "Twitter / X",
    description: "Product updates, releases, and ecosystem news as it happens.",
    href: "/community",
  },
  {
    icon: MessagesSquareIcon,
    title: "Forum",
    description: "Longer-form discussions, integration patterns, and answers that stick around.",
    href: "/community",
  },
];
</script>

<template>
  <Head>
    <title>Community | Kasway</title>
    <meta name="description" content="Connect with merchants, developers, and the Kasway team." />
  </Head>
  <LandingLayout>
    <LandingPageHeader
      title="Build alongside the Kaspa ecosystem"
      subtitle="Connect with merchants, developers, and the Kasway team."
    />

    <LandingSection class="border-t">
      <div class="grid grid-cols-1 md:grid-cols-2">
        <LandingFeatureCard
          v-for="(channel, i) in channels"
          :key="channel.title"
          :icon="channel.icon"
          :title="channel.title"
          :description="channel.description"
          :href="channel.href"
          :external="channel.external"
          arrow
          class="min-h-[200px]"
          :class="[i % 2 === 0 ? 'md:border-r' : '', i < channels.length - 2 ? 'border-b' : '']"
        />
      </div>
    </LandingSection>

    <LandingCta>
      Ready to <span class="text-primary">join the conversation</span>?
      <template #actions>
        <LandingLinkButton href="https://github.com/furatamasensei/kasway" external>
          Visit GitHub
        </LandingLinkButton>
        <LandingLinkButton href="/access" variant="outline">Get started</LandingLinkButton>
      </template>
    </LandingCta>
  </LandingLayout>
</template>
