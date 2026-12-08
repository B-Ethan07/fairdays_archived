<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { isEmployed, type Character } from "../../engine";
import { useWorkSummary } from "../../composables/useWorkSummary";

const props = defineProps<{ character: Character }>();
const { t } = useI18n();
const work = useWorkSummary(() => props.character);

/** Seules les lignes pertinentes : école si scolarisé, rang et expérience si employé. */
const lines = computed<string[]>(() => {
    const p = props.character;
    const w = work.value;
    const rows: [string, string | number][] = [];
    if (p.education.stage !== "none") {
        rows.push(
            ["character_sheet.education", w.stage],
            ["character_sheet.track", w.track],
            ["character_sheet.school_performance", p.education.performance],
        );
    }
    rows.push(["character_sheet.diplomas", w.diplomas], ["character_sheet.profession", w.profession]);
    if (isEmployed(p.career)) {
        rows.push(["character_sheet.rank", w.rank], ["character_sheet.experience", p.career.experience]);
    }
    return rows.map(([key, value]) => t(key, { value }));
});
</script>

<template>
    <div class="lines">
        <p v-for="(line, i) in lines" :key="i">{{ line }}</p>
    </div>
</template>

<style scoped>
.lines {
    display: grid;
    gap: 0.25rem;
}

p {
    margin: 0;
}
</style>