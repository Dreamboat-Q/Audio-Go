<script setup lang="ts">
import { DownloadIcon, ExternalLinkIcon } from '@lucide/vue'
import { links } from '@/core/links'
import ActionButton from '@/components/shared/ActionButton.vue'
import AndroidLogo from '@/components/shared/AndroidLogo.vue'
</script>

<template>
  <article class="offset-shadow flex flex-col border border-primary bg-card">
    <header class="flex items-center gap-x-3 border-b border-primary bg-secondary px-4 py-3 sm:px-5 sm:py-4">
      <span class="border border-primary bg-card p-2 text-primary">
        <AndroidLogo class="size-5" />
      </span>
      <div class="flex flex-col">
        <h3 class="font-[Black_Ops_One] text-lg text-primary sm:text-xl">Android player</h3>
        <p class="font-mono text-xs text-muted-foreground">Android 8.0+ · ARM64 debug APK</p>
      </div>
    </header>
    <div class="flex flex-col gap-4 p-4 sm:p-5">
      <p class="font-mono text-xs leading-relaxed text-secondary-foreground">
        The current CI artifact is a debug APK for development and coordinated playback acceptance.
      </p>
      <ActionButton :href="links.testBuilds" external>
        <DownloadIcon class="size-4" />
        <span>Find Android APK</span>
        <ExternalLinkIcon class="size-3.5" />
      </ActionButton>
    </div>
  </article>
</template>
