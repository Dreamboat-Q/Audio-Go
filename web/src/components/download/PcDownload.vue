<script setup lang="ts">
import { MonitorIcon, DownloadIcon, ExternalLinkIcon } from '@lucide/vue'
import { links } from '@/core/links'
import ActionButton from '@/components/shared/ActionButton.vue'
</script>

<template>
  <article class="offset-shadow flex flex-col border border-primary bg-card">
    <header class="flex items-center gap-x-3 border-b border-primary bg-secondary px-4 py-3 sm:px-5 sm:py-4">
      <span class="border border-primary bg-card p-2 text-primary">
        <MonitorIcon class="size-5" />
      </span>
      <div class="flex flex-col">
        <h3 class="font-[Black_Ops_One] text-lg text-primary sm:text-xl">Windows sender</h3>
        <p class="font-mono text-xs text-muted-foreground">Windows 10+ · x64</p>
      </div>
    </header>
    <div class="flex flex-col gap-4 p-4 sm:p-5">
      <p class="font-mono text-xs leading-relaxed text-secondary-foreground">
        The current CI artifact is a portable Windows x64 test folder containing the desktop executable.
      </p>
      <ActionButton :href="links.testBuilds" external>
        <DownloadIcon class="size-4" />
        <span>Find Windows test build</span>
        <ExternalLinkIcon class="size-3.5" />
      </ActionButton>
    </div>
  </article>
</template>
