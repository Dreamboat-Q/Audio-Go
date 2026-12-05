<script setup lang="ts">
import type { Component } from 'vue'
import {
  ActivityIcon,
  LayersIcon,
  ShieldCheckIcon,
  SlidersHorizontalIcon,
  SmartphoneIcon,
  WifiIcon,
} from '@lucide/vue'
import SectionHeading from '@/components/shared/SectionHeading.vue'
import FeatureCard from './FeatureCard.vue'

interface Feature {
  icon: Component
  title: string
  body: string
  tag: string
}

const features: Feature[] = [
  {
    icon: SmartphoneIcon,
    title: 'Multiple phones',
    body: 'Connect more than one Android phone. Each phone keeps its own playback, audio source, bitrate and buffer settings.',
    tag: 'Independent playback',
  },
  {
    icon: WifiIcon,
    title: 'Wi-Fi / LAN only',
    body: 'The PC and phone use the same reachable wireless network. Phone hotspots are supported; manual IP is an alternate discovery method.',
    tag: 'No cable connection modes',
  },
  {
    icon: ActivityIcon,
    title: 'Adaptive playback buffer',
    body: 'The player monitors packet arrival patterns and adjusts its jitter-buffer target to balance smooth playback and delay.',
    tag: 'Adaptive and fixed presets',
  },
  {
    icon: ShieldCheckIcon,
    title: 'Authenticated pairing',
    body: 'Initial pairing compares a six-digit code. The control channel uses TLS and a stored device identity for later reconnection.',
    tag: 'TLS control channel',
  },
  {
    icon: LayersIcon,
    title: 'Desktop or one application',
    body: 'Capture the Windows desktop mix or an individual application. Phones selecting the same source can share capture.',
    tag: 'Windows audio capture',
  },
  {
    icon: SlidersHorizontalIcon,
    title: 'Audio quality controls',
    body: 'Choose Opus or uncompressed PCM, adjust bitrate and gain, and optionally match phone volume to the PC.',
    tag: 'Per-phone controls',
  },
]

const specs: string[] = ['48 kHz stereo', '10 ms production frames', 'Opus or PCM']
</script>

<template>
  <section id="features" class="flex flex-col items-center justify-center gap-y-10 px-4 py-20 sm:px-6 sm:py-24 lg:px-10">
    <SectionHeading
      eyebrow="Current feature set"
      title="What Audio-Go does"
      subtitle="Windows sends audio; Android receives and plays it over Wi-Fi / LAN."
    />

    <ul class="grid w-full max-w-6xl grid-cols-1 gap-4 sm:gap-5 md:grid-cols-2 lg:grid-cols-3">
      <FeatureCard
        v-for="feature in features"
        :key="feature.title"
        :icon="feature.icon"
        :title="feature.title"
        :body="feature.body"
        :tag="feature.tag"
      />
    </ul>

    <ul class="flex w-full max-w-6xl flex-col divide-y divide-border border border-primary bg-secondary sm:flex-row sm:divide-x sm:divide-y-0">
      <li v-for="spec in specs" :key="spec" class="font-mono flex-1 px-4 py-3 text-center text-xs font-bold text-secondary-foreground sm:text-sm">
        {{ spec }}
      </li>
    </ul>
  </section>
</template>
