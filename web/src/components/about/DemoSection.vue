<script setup lang="ts">
import SectionHeading from '@/components/shared/SectionHeading.vue'

const steps = [
  { title: 'Install the Windows and Android apps', body: 'Start the desktop sender on Windows and open the player on your Android phone.' },
  { title: 'Join the same Wi-Fi / LAN', body: 'Both devices must be on the same reachable wireless network. A phone hotspot also works when both devices join it.' },
  { title: 'Pair once, then connect', body: 'Compare the six-digit code on both devices and approve the initial pairing. The phone can reconnect over the same LAN.' },
  { title: 'Choose audio and play', body: 'Select the Windows desktop mix or an individual application, then adjust playback and quality settings on the phone.' },
]
</script>

<template>
  <section id="demo" class="flex flex-col items-center justify-center gap-y-10 px-4 py-20 sm:px-6 sm:py-24 lg:px-10">
    <SectionHeading
      eyebrow="How it works"
      title="A wireless PC-to-phone audio path"
      subtitle="No USB, ADB or wired tether connection is supported."
    />
    <ol class="grid w-full max-w-5xl grid-cols-1 gap-3 sm:grid-cols-2">
      <li v-for="(step, index) in steps" :key="step.title" class="offset-shadow flex gap-4 border border-primary bg-card p-5">
        <span class="font-mono flex size-8 shrink-0 items-center justify-center border border-primary bg-secondary text-sm font-bold text-primary">{{ index + 1 }}</span>
        <div class="flex flex-col gap-y-2">
          <h3 class="font-mono text-sm font-bold text-primary">{{ step.title }}</h3>
          <p class="font-mono text-xs leading-relaxed text-secondary-foreground">{{ step.body }}</p>
        </div>
      </li>
    </ol>
    <p class="max-w-3xl text-center font-mono text-xs leading-relaxed text-muted-foreground">
      Audio runs over Wi-Fi / LAN UDP. Manual IP entry only changes how the PC is discovered; it does not add another transport.
    </p>
  </section>
</template>
