<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { renderLog } from "../../i18n/render";
import type { YearEntry } from "../../stores/game";

const props = defineProps<{ years: YearEntry[] }>();
const { t } = useI18n();

/** Année la plus récente en haut. */
const recent = computed(() => [...props.years].reverse());
</script>

<template>
    <section class="log">
        <article v-for="year in recent" :key="year.age" class="card">
            <h3>{{ t("ui.year_header", { age: year.age, money: year.money }) }}</h3>
            <p v-if="year.logs.length === 0" class="muted">{{ t("ui.no_event") }}</p>
            <p v-for="(log, i) in year.logs" :key="i" class="line">{{ renderLog(log, t) }}</p>
        </article>
    </section>
</template>

<style scoped>
.log {
    display: grid;
    gap: 0.75rem;
}

h3 {
    font-family: var(--font-mono);
    font-size: 0.85rem;
    color: var(--accent);
    margin-bottom: 0.5rem;
}

.line {
    white-space: pre-line;
    margin: 0.3rem 0;
}

.muted {
    color: var(--text-muted);
}
</style>