<script setup lang="ts">
import { useI18n } from "vue-i18n";
import { SPEEDS, type Speed } from "../../composables/usePlayback";

defineProps<{
    age: number;
    playing: boolean;
    speed: Speed;
    progress: number;
    disabled: boolean;
}>();
defineEmits<{ toggle: []; setSpeed: [speed: Speed]; skip: [] }>();

const { t } = useI18n();
</script>

<template>
    <section class="card playback">
        <div class="head">
            <strong class="age">{{ t("ui.age", { age }) }}</strong>
            <div class="track">
                <div class="fill" :style="{ width: Math.min(progress, 1) * 100 + '%' }" />
            </div>
        </div>

        <div class="controls">
            <button class="primary" :disabled="disabled" @click="$emit('toggle')">
                {{ playing ? t("ui.pause") : t("ui.play") }}
            </button>
            <button v-for="s in SPEEDS" :key="s" :aria-pressed="s === speed" :class="{ active: s === speed }"
                @click="$emit('setSpeed', s)">
                {{ s }}×
            </button>
            <button :disabled="disabled" @click="$emit('skip')">{{ t("ui.next_decision") }} »</button>
        </div>
    </section>
</template>

<style scoped>
.playback {
    display: grid;
    gap: 0.75rem;
}

.head {
    display: grid;
    gap: 0.4rem;
}

.age {
    font-family: var(--font-serif);
    font-size: 1.4rem;
}

.track {
    height: 0.4rem;
    background: var(--surface-2);
    border-radius: 999px;
    overflow: hidden;
}

.fill {
    height: 100%;
    background: var(--accent);
}

.controls {
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem;
}

button.active {
    border-color: var(--accent);
    background: var(--accent-soft);
}
</style>