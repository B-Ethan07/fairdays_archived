<script setup lang="ts">
import { useI18n } from "vue-i18n";
import type { Character } from "../../engine";
import { usePersonText } from "../../composables/usePersonText";

defineProps<{ character: Character }>();
const { t } = useI18n();
const { shortLabel } = usePersonText();
</script>

<template>
    <section class="card">
        <ul>
            <li>{{ t("birth.father", { text: shortLabel(character.family.father) }) }}</li>
            <li>{{ t("birth.mother", { text: shortLabel(character.family.mother) }) }}</li>
        </ul>
        <h3>{{ t("birth.siblings") }}</h3>
        <p v-if="character.family.siblings.length === 0" class="muted">{{ t("birth.only_child") }}</p>
        <ul v-else>
            <li v-for="(s, i) in character.family.siblings" :key="i">{{ shortLabel(s) }}</li>
        </ul>
    </section>
</template>

<style scoped>
ul {
    list-style: none;
    margin: 0 0 0.75rem;
    padding: 0;
    display: grid;
    gap: 0.3rem;
}

h3 {
    color: var(--text-muted);
    font-size: 0.8rem;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    margin-bottom: 0.4rem;
}

.muted {
    color: var(--text-muted);
    margin: 0;
}
</style>