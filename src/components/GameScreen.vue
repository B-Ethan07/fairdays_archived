<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";
import { STATS, availableActivities, type Stat } from "../engine";
import { renderLog } from "../i18n/render";
import { useGameStore } from "../stores/game";
import CharacterSheet from "./CharacterSheet.vue";

const { t, locale } = useI18n();
const store = useGameStore();

const training = ref<Stat | null>(null);
const activity = ref<string | null>(null);
const workHard = ref(false);
const studyHard = ref(false);

const activities = computed(() => (store.game ? availableActivities(store.game) : []));

onMounted(() => {
    if (!store.game) store.start();
});

function advance() {
    store.advance({
        training: training.value ?? undefined,
        activity: activity.value ?? undefined,
        workHard: workHard.value && store.canWorkHard,
        studyHard: studyHard.value && store.canStudyHard,
    });
    training.value = null;
    activity.value = null;
    workHard.value = false;
    studyHard.value = false;
}

function switchLocale() {
    locale.value = locale.value === "en" ? "fr" : "en";
}
</script>

<template>
    <main>
        <header>
            <button @click="switchLocale">{{ locale === "en" ? "FR" : "EN" }}</button>
            <button @click="store.start()">{{ t("ui.new_game") }}</button>
        </header>

        <section class="log">
            <article v-for="(year, i) in store.years" :key="i">
                <h3>{{ t("ui.year_header", { age: year.age, money: year.money }) }}</h3>
                <p v-if="year.logs.length === 0">{{ t("ui.no_event") }}</p>
                <p v-for="(log, j) in year.logs" :key="j" class="line">{{ renderLog(log, t) }}</p>
            </article>
        </section>

        <section v-if="store.pendingDef" class="choices">
            <p>{{ t(`life.${store.pendingDef.id}.prompt`) }}</p>
            <button v-for="(c, i) in store.choices" :key="c.id" @click="store.choose(i)">
                {{ t(`life.${store.pendingDef.id}.${c.id}.label`) }}
            </button>
        </section>

        <section v-else-if="store.game && !store.over" class="actions">
            <label>
                {{ t("ui.train") }}
                <select v-model="training" :disabled="!store.canTrain || activity !== null">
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

            <label v-if="store.canWorkHard">
                <input type="checkbox" v-model="workHard" /> {{ t("ui.work_hard") }}
            </label>
            <label v-if="store.canStudyHard">
                <input type="checkbox" v-model="studyHard" /> {{ t("ui.study_hard") }}
            </label>

            <button @click="advance">{{ t("ui.advance") }}</button>
        </section>

        <p v-else-if="store.over">{{ t("ui.game_over") }}</p>

        <CharacterSheet v-if="store.game" :character="store.game.player" />
    </main>
</template>

<style scoped>
.line {
    white-space: pre-line;
    margin: 0.25rem 0;
}

.log,
.choices,
.actions {
    margin: 1rem 0;
}

.actions label,
.choices button {
    display: block;
    margin: 0.4rem 0;
}
</style>