<script setup lang="ts">
import { computed, ref } from "vue";
import { useI18n } from "vue-i18n";
import type { EventDef } from "../../engine";
import { RECENT_ACTIVITIES_MAX, useGameStore } from "../../stores/game";
import BottomSheet from "../ui/BottomSheet.vue";
import ActivityList from "./ActivityList.vue";
import HardToggles from "./HardToggles.vue";
import PlaybackControls from "./PlaybackControls.vue";
import TrainingSelect from "./TrainingSelect.vue";

const SHORTCUT_COUNT = RECENT_ACTIVITIES_MAX;

const { t } = useI18n();
const store = useGameStore();
const activityOpen = ref(false);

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
</script>

<template>
    <section class="card actions">
        <TrainingSelect />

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

        <HardToggles />

        <button class="primary" :disabled="!store.canAdvanceManually" @click="store.advance()">
            {{ t("ui.advance") }}
        </button>
        <PlaybackControls />

        <BottomSheet v-model="activityOpen" :title="t('ui.activity')">
            <ActivityList @picked="activityOpen = false" />
        </BottomSheet>
    </section>
</template>

<style scoped>
.actions {
    display: grid;
    gap: 0.75rem;
}

.field {
    display: grid;
    gap: 0.25rem;
}

.row {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
}
</style>