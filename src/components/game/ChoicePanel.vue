<script setup lang="ts">
import { useI18n } from "vue-i18n";
import type { Choice, EventDef } from "../../engine";

defineProps<{ def: EventDef; choices: Choice[] }>();
defineEmits<{ choose: [index: number] }>();

const { t } = useI18n();
</script>

<template>
    <section class="card choices">
        <p class="prompt">{{ t(`life.${def.id}.prompt`) }}</p>
        <button v-for="(c, i) in choices" :key="c.id" @click="$emit('choose', i)">
            {{ t(`life.${def.id}.${c.id}.label`) }}
        </button>
    </section>
</template>

<style scoped>
.choices {
    display: grid;
    gap: 0.5rem;
    border-color: var(--accent);
}

.prompt {
    margin: 0 0 0.25rem;
    font-family: var(--font-serif);
    font-size: 1.1rem;
}

button {
    text-align: left;
}
</style>