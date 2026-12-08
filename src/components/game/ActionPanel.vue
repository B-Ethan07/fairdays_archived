<script setup lang="ts">
import { computed, ref } from "vue";
import { useI18n } from "vue-i18n";
import { STATS, type EventDef, type Stat } from "../../engine";
import { RECENT_ACTIVITIES_MAX, useGameStore } from "../../stores/game";
import BottomSheet from "../ui/BottomSheet.vue";
import PlaybackControls from "./PlaybackControls.vue";

const SHORTCUT_COUNT = RECENT_ACTIVITIES_MAX;

const { t } = useI18n();
const store = useGameStore();
const activityOpen = ref(false);

const training = computed<Stat | null>({
    get: () => store.plan.training,
    set: (stat) => store.setTraining(stat),
});

/** Raccourcis : activités récentes d'abord, puis ordre du JSON. L'activité choisie reste toujours visible. */
const shortcuts = computed<EventDef[]>(() => {
    const byId = new Map(store.activities.map((a) => [a.id, a]));
    const ids = [...store.recentActivities, ...store.activities.map((a) => a.id)];
    const picked: EventDef[] = [];
    for (const id of ids) {
        const def = byId.get(id);
        if (def && !picked.includes(def)) picked.push(def);
        if (picked.length === SHORTCUT_COUNT) break;
    }
    const selected = store.plan.activity ? byId.get(store.plan.activity) : undefined;
    if (selected && !picked.includes(selected)) picked[picked.length - 1] = selected;
    return picked;
});

function toggleActivity(id: string) {
    store.setActivity(store.plan.activity === id ? null : id);
}

function chooseFromSheet(id: string) {
    store.setActivity(id);
    activityOpen.value = false;
}
</script>

<template>
    <section class="card actions">
        <label>
            {{ t("ui.train") }}
            <select v-model="training" :disabled="!store.canTrain">
                <option :value="null">{{ t("ui.none") }}</option>
                <option v-for="s in STATS" :key="s" :value="s">{{ t(`stats.${s}.name`) }}</option>
            </select>
        </label>

        <div class="field">
            <span>{{ t("ui.activity") }}</span>
            <div class="row">
                <button v-for="a in shortcuts" :key="a.id" type="button" :aria-pressed="store.plan.activity === a.id"
                    @click="toggleActivity(a.id)">
                    {{ t(`life.${a.id}.label`) }}
                </button>
                <button type="button" :disabled="store.activities.length === 0" @click="activityOpen = true">
                    {{ t("ui.all_activities") }}
                </button>
            </div>
        </div>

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

        <button class="primary" :disabled="!store.canAdvanceManually" @click="store.advance()">
            {{ t("ui.advance") }}
        </button>
        <PlaybackControls />

        <BottomSheet v-model="activityOpen" :title="t('ui.activity')">
            <ul class="list">
                <li v-for="a in store.activities" :key="a.id">
                    <button type="button" :aria-pressed="store.plan.activity === a.id" @click="chooseFromSheet(a.id)">
                        {{ t(`life.${a.id}.label`) }}
                    </button>
                </li>
            </ul>
        </BottomSheet>
    </section>
</template>

<style scoped>
.actions {
    display: grid;
    gap: 0.75rem;
}

label,
.field {
    display: grid;
    gap: 0.25rem;
}

.row {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
}

.list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 0.4rem;
}

.list button {
    width: 100%;
    text-align: left;
}
</style>