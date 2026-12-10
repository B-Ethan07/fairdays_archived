<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { STATS, type Stat } from "../../engine";
import { useGameStore } from "../../stores/game";

const { t } = useI18n();
const store = useGameStore();

const training = computed<Stat | null>({
    get: () => store.plan.training,
    set: (stat) => store.setTraining(stat),
});
</script>

<template>
    <label>
        {{ t("ui.train") }}
        <select v-model="training" :disabled="!store.canTrain">
            <option :value="null">{{ t("ui.none") }}</option>
            <option v-for="s in STATS" :key="s" :value="s">{{ t(`stats.${s}.name`) }}</option>
        </select>
    </label>
</template>

<style scoped>
label {
    display: grid;
    gap: 0.25rem;
}
</style>