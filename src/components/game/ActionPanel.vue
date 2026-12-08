<script setup lang="ts">
import { ref } from "vue";
import { useI18n } from "vue-i18n";
import { STATS, type EventDef, type Stat, type YearOptions } from "../../engine";

const props = defineProps<{
    activities: readonly EventDef[];
    canTrain: boolean;
    canWorkHard: boolean;
    canStudyHard: boolean;
}>();
const emit = defineEmits<{ advance: [options: YearOptions] }>();

const { t } = useI18n();

const training = ref<Stat | null>(null);
const activity = ref<string | null>(null);
const workHard = ref(false);
const studyHard = ref(false);

function submit() {
    emit("advance", {
        training: training.value ?? undefined,
        activity: activity.value ?? undefined,
        workHard: workHard.value && props.canWorkHard,
        studyHard: studyHard.value && props.canStudyHard,
    });
    training.value = null;
    activity.value = null;
    workHard.value = false;
    studyHard.value = false;
}
</script>

<template>
    <section class="card actions">
        <label>
            {{ t("ui.train") }}
            <select v-model="training" :disabled="!canTrain || activity !== null">
                <option :value="null">{{ t("ui.none") }}</option>
                <option v-for="s in STATS" :key="s" :value="s">{{ t(`stats.${s}.name`) }}</option>
            </select>
        </label>

        <label>
            {{ t("ui.activity") }}
            <select v-model="activity" :disabled="training !== null">
                <option :value="null">{{ t("ui.none") }}</option>
                <option v-for="a in activities" :key="a.id" :value="a.id">
                    {{ t(`life.${a.id}.label`) }}
                </option>
            </select>
        </label>

        <label v-if="canWorkHard"><input v-model="workHard" type="checkbox" /> {{ t("ui.work_hard") }}</label>
        <label v-if="canStudyHard"><input v-model="studyHard" type="checkbox" /> {{ t("ui.study_hard") }}</label>

        <button class="primary" @click="submit">{{ t("ui.advance") }}</button>
    </section>
</template>

<style scoped>
.actions {
    display: grid;
    gap: 0.75rem;
}

label {
    display: grid;
    gap: 0.25rem;
}
</style>