<script setup lang="ts">
import { useAccordion } from '@/composables/useAccordion'
import SectionHeading from '@/components/shared/SectionHeading.vue'
import FaqItem from './FaqItem.vue'

interface Question {
  id: string
  question: string
  answer: string
}

const questions: Question[] = [
  {
    id: 'discovery',
    question: 'The phone cannot find my PC',
    answer: 'Both devices must be on the same reachable Wi-Fi/LAN. Guest Wi-Fi, VPNs and router client isolation can hide the PC. Confirm Audio-Go is running and allow UDP 23555-23556 plus TCP 23559 through the Windows firewall. If discovery fails, enter the PC address manually while staying on the same network.',
  },
  {
    id: 'latency',
    question: 'Does the latency number show total speaker delay?',
    answer: 'No. The displayed value is a partial path estimate based on phone buffering, RTT/2 and the granted Android output queue. It does not fully measure Windows capture/encoding, decoder delay, the final DAC or Bluetooth output. RTT/2 assumes approximate path symmetry.',
  },
  {
    id: 'screen-off',
    question: 'Why can buffering increase when the phone screen turns off?',
    answer: 'Some Android devices batch Wi-Fi packets more heavily in screen-off or power-saving states. The adaptive jitter buffer may grow to avoid dropouts. The exact behaviour depends on the phone, Wi-Fi chipset and vendor power policy.',
  },
  {
    id: 'pairing',
    question: 'Why is there a six-digit pairing step?',
    answer: 'The code lets you compare the pairing exchange on the PC and phone before authorizing the phone. After approval, the phone stores the PC identity so normal reconnects do not require repeating the initial pairing.',
  },
  {
    id: 'encryption',
    question: 'Is the audio encrypted?',
    answer: 'The control channel uses TLS and device authentication. The real-time UDP audio packets are not encrypted or authenticated, so use a trusted Wi-Fi/LAN. Pairing protects control access; it does not add confidentiality to the audio datagrams.',
  },
  {
    id: 'transport',
    question: 'Can I connect by USB, ADB or Ethernet tethering?',
    answer: 'No. Audio-Go supports Wi-Fi/LAN only, including a phone hotspot when both devices are connected to the same wireless network. Manual IP entry is only another way to discover the same wireless peer.',
  },
  {
    id: 'microphone',
    question: 'Does the current version send phone microphone audio to Windows?',
    answer: 'That feature is deferred. Phone-microphone-to-Windows streaming and virtual-microphone output will be reconsidered only after the current playback work, automated checks and the coordinated Windows + Android device-acceptance pass are complete.',
  },
  {
    id: 'platforms',
    question: 'Are macOS, Linux or iOS supported?',
    answer: 'No. The delivery targets are Windows desktop and Android. Other platforms are outside the project scope.',
  },
]

const { isOpen, toggle } = useAccordion()
</script>

<template>
  <section id="faq" class="flex flex-col items-center justify-center gap-y-10 px-4 py-20 sm:px-6 sm:py-24 lg:px-10">
    <SectionHeading eyebrow="FAQ" title="Common questions" />
    <ul class="flex w-full max-w-3xl flex-col gap-y-3">
      <FaqItem
        v-for="entry in questions"
        :key="entry.id"
        :question="entry.question"
        :answer="entry.answer"
        :is-open="isOpen(entry.id)"
        @toggle="toggle(entry.id)"
      />
    </ul>
  </section>
</template>
