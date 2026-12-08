<script setup lang="ts">
import { useI18n } from "vue-i18n";
import { useGameStore } from "../../stores/game";

const { t } = useI18n();
const store = useGameStore();
</script>

<template>
    <div v-if="store.canWorkHard || store.canStudyHard" class="row">
        <button v-if="store.canWorkHard" type="button" :aria-pressed="store.plan.workHard"
            @click="store.toggleWorkHard()">
            {{ t("ui.work_hard") }}
        </button>
        <button v-if="store.canStudyHard" type="button" :aria-pressed="store.plan.studyHard"
            @click="store.toggleStudyHard()">
            {{ t("ui.study_hard") }}
        </button>
    </div>
</template>

<style scoped>
.row {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
}
</style>