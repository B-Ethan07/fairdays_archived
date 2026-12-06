<script setup lang="ts">
import { useI18n } from "vue-i18n";
import { STATS, type Character } from "../../engine";

defineProps<{ character: Character }>();
const { t } = useI18n();
</script>

<template>
    <section class="card">
        <ul class="bars">
            <li>
                <span>{{ t("character_sheet.health", { value: "" }).replace(/:\s*$/, "") }}</span>
                <span class="track"><span class="fill health" :style="{ width: character.health + '%' }" /></span>
                <span class="value">{{ character.health }}</span>
            </li>
            <li v-for="s in STATS" :key="s">
                <span>{{ t(`stats.${s}.name`) }}</span>
                <span class="track"><span class="fill" :style="{ width: character.stats[s] + '%' }" /></span>
                <span class="value">{{ character.stats[s] }}</span>
            </li>
        </ul>
        <p>{{ t("character_sheet.money", { value: character.money }) }}</p>
        <p>{{ t("character_sheet.reputation", { value: character.reputation }) }}</p>
    </section>
</template>

<style scoped>
.bars {
    list-style: none;
    margin: 0 0 1rem;
    padding: 0;
    display: grid;
    gap: 0.5rem;
}

.bars li {
    display: grid;
    grid-template-columns: 6rem 1fr 2rem;
    align-items: center;
    gap: 0.6rem;
}

.track {
    height: 0.5rem;
    background: var(--surface-2);
    border-radius: 999px;
    overflow: hidden;
}

.fill {
    display: block;
    height: 100%;
    background: var(--accent);
}

.fill.health {
    background: #4fb77a;
}

.value {
    text-align: right;
    font-family: var(--font-mono);
}

p {
    margin: 0.2rem 0;
    color: var(--text-muted);
}
</style>