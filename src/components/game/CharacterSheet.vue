<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import type { Character } from "../../engine";
import { useWorkSummary } from "../../composables/useWorkSummary";

const props = defineProps<{ character: Character }>();
const { t } = useI18n();
const work = useWorkSummary(() => props.character);

const lines = computed<string[]>(() => {
    const p = props.character;
    const w = work.value;
    const yesNo = (v: boolean) => t(v ? "character_sheet.yes" : "character_sheet.no");

    const rows: [string, string | number][] = [
        ["character_sheet.age", p.person.age],
        ["character_sheet.health", p.health],
        ["character_sheet.money", p.money],
        ["character_sheet.reputation", p.reputation],
        ["character_sheet.family_estate", p.family.estate],
        ["character_sheet.culture", t(`cultures.${p.culture}.name`)],
        ["character_sheet.subculture", t(`cultures.${p.culture}.subcultures.${p.subculture}.name`)],
        ["character_sheet.class", t(`cultures.${p.culture}.classes.${p.class}`)],
        ["character_sheet.education", w.stage],
        ["character_sheet.track", w.track],
        ["character_sheet.school_performance", p.education.performance],
        ["character_sheet.diplomas", w.diplomas],
        ["character_sheet.profession", w.profession],
        ["character_sheet.rank", w.rank],
        ["character_sheet.experience", p.career.experience],
        ["character_sheet.married", yesNo(p.person.spouseId !== undefined)],
        ["character_sheet.apprenticed", yesNo(p.career.apprenticeship !== "never")],
        ["character_sheet.graduated", yesNo(p.career.apprenticeship === "graduated")],
    ];

    const text = rows.map(([key, value]) => t(key, { value }));
    const stats = (["physical", "looks", "intellect", "charisma", "magic"] as const).map(
        (s) => `${t(`stats.${s}.name`)}: ${p.stats[s]}`,
    );
    return [...text, t("character_sheet.stats"), ...stats];
});
</script>

<template>
    <aside>
        <h2>{{ t("character_sheet.title") }}</h2>
        <p v-for="(line, i) in lines" :key="i">{{ line }}</p>
    </aside>
</template>