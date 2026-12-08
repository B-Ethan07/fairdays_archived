<script setup lang="ts">
import { useI18n } from "vue-i18n";
import { SPEEDS, useGameStore } from "../../stores/game";

const { t } = useI18n();
const store = useGameStore();
</script>

<template>
    <div class="playback">
        <button type="button" :aria-label="t(store.auto ? 'ui.pause' : 'ui.play')"
            :disabled="!store.auto && !store.canAdvance" @click="store.toggleAuto()">
            {{ store.auto ? "⏸" : "▶" }}
        </button>
        <button v-for="s in SPEEDS" :key="s" type="button" :aria-pressed="store.speed === s" @click="store.setSpeed(s)">
            ×{{ s }}
        </button>
    </div>
</template>

<style scoped>
.playback {
    display: flex;
    gap: 0.5rem;
}
</style>