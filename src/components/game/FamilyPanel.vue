<script setup lang="ts">
import { useI18n } from "vue-i18n";
import { useGameStore } from "../../stores/game";
import { usePersonText } from "../../composables/usePersonText";

const { t } = useI18n();
const store = useGameStore();
const { shortLabel } = usePersonText();
</script>

<template>
    <section v-if="store.family" class="card">
        <ul>
            <li v-for="p in store.family.parents" :key="p.id">
                {{ t(p.gender === "male" ? "birth.father" : "birth.mother", { text: shortLabel(p) }) }}
            </li>
            <li v-if="store.family.spouse">{{ t("birth.spouse", { text: shortLabel(store.family.spouse) }) }}</li>
        </ul>

        <h3>{{ t("birth.siblings") }}</h3>
        <p v-if="store.family.siblings.length === 0" class="muted">{{ t("birth.only_child") }}</p>
        <ul v-else>
            <li v-for="s in store.family.siblings" :key="s.id">{{ shortLabel(s) }}</li>
        </ul>

        <template v-if="store.family.children.length > 0">
            <h3>{{ t("birth.children") }}</h3>
            <ul>
                <li v-for="c in store.family.children" :key="c.id">{{ shortLabel(c) }}</li>
            </ul>
        </template>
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