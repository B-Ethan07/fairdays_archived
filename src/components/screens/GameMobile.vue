<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { useGameStore } from "../../stores/game";
import LocaleSwitcher from "../LocaleSwitcher.vue";
import ActivityList from "../game/ActivityList.vue";
import CharacterSheet from "../game/CharacterSheet.vue";
import FamilyPanel from "../game/FamilyPanel.vue";
import HardToggles from "../game/HardToggles.vue";
import LifeLog from "../game/LifeLog.vue";
import PlaybackControls from "../game/PlaybackControls.vue";
import StatsPanel from "../game/StatsPanel.vue";
import TrainingSelect from "../game/TrainingSelect.vue";
import WorkPanel from "../game/WorkPanel.vue";
import BottomSheet from "../ui/BottomSheet.vue";

type SheetName = "character" | "work" | "family" | "activity";

/** En dessous de cette distance du bas, un nouvel événement fait défiler la timeline. */
const NEAR_BOTTOM_PX = 80;

const { t } = useI18n();
const store = useGameStore();
const player = computed(() => store.game?.player ?? null);

// --- Tiroirs : un seul ouvert à la fois ---------------------------------------

const sheet = ref<SheetName | null>(null);

function sheetModel(name: SheetName) {
    return computed({
        get: () => sheet.value === name,
        set: (open) => {
            if (open) sheet.value = name;
            else if (sheet.value === name) sheet.value = null;
        },
    });
}
const characterOpen = sheetModel("character");
const workOpen = sheetModel("work");
const familyOpen = sheetModel("family");
const activityOpen = sheetModel("activity");

// L'événement à choix prend la main : on ferme le tiroir ouvert.
watch(() => store.pendingDef, (def) => { if (def) sheet.value = null; });

// --- Timeline : seule zone qui défile ------------------------------------------

const scroller = ref<HTMLElement | null>(null);
const entryCount = computed(() => store.years.reduce((n, y) => n + 1 + y.logs.length, 0));

const isNearBottom = () => {
    const el = scroller.value;
    return !el || el.scrollHeight - el.scrollTop - el.clientHeight <= NEAR_BOTTOM_PX;
};
const scrollToBottom = () => scroller.value?.scrollTo({ top: scroller.value.scrollHeight });

// flush "pre" : on mesure AVANT la mise à jour du DOM, sinon le nouveau contenu fausse le calcul.
watch(
    entryCount,
    async () => {
        const stick = isNearBottom();
        await nextTick();
        if (stick) scrollToBottom();
    },
    { flush: "pre" },
);
onMounted(scrollToBottom);
</script>

<template>
    <main v-if="player" class="mobile">
        <header class="top card">
            <div class="who">
                <strong>{{ player.person.name }}</strong>
                <span class="muted">
                    {{ t("character_sheet.age", { value: player.person.age }) }} ·
                    {{ t("character_sheet.money", { value: player.money }) }}
                </span>
            </div>
            <button type="button" @click="characterOpen = true">{{ t("ui.character") }}</button>
        </header>

        <div ref="scroller" class="timeline">
            <LifeLog :years="store.years" order="oldest-first" />
            <p v-if="store.over" class="card over">{{ t("ui.game_over") }}</p>
        </div>

        <footer class="bottom">
            <PlaybackControls />
            <nav class="nav">
                <button type="button" @click="workOpen = true">{{ t("ui.work_education") }}</button>
                <button type="button" class="primary age" :disabled="!store.canAdvanceManually"
                    @click="store.advance()">
                    {{ t("ui.age") }}
                </button>
                <button type="button" @click="familyOpen = true">{{ t("ui.family") }}</button>
                <button type="button" @click="activityOpen = true">{{ t("ui.activity") }}</button>
            </nav>
        </footer>

        <BottomSheet v-model="characterOpen" :title="t('ui.character')">
            <StatsPanel :character="player" />
            <CharacterSheet :character="player" />
            <div class="row">
                <LocaleSwitcher />
                <button type="button" @click="store.goHome()">{{ t("ui.new_game") }}</button>
            </div>
        </BottomSheet>

        <BottomSheet v-model="workOpen" :title="t('ui.work_education')">
            <WorkPanel :character="player" />
            <HardToggles />
        </BottomSheet>

        <BottomSheet v-model="familyOpen" :title="t('ui.family')">
            <FamilyPanel :character="player" />
        </BottomSheet>

        <BottomSheet v-model="activityOpen" :title="t('ui.activity')">
            <TrainingSelect />
            <ActivityList @picked="sheet = null" />
        </BottomSheet>
    </main>
</template>

<style scoped>
/* Hauteur exacte de l'écran visible (dvh) : la page ne défile pas, seule la timeline le fait. */
.mobile {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto;
    gap: 0.5rem;
    height: 100dvh;
    max-width: 40rem;
    margin: 0 auto;
    padding: calc(0.5rem + env(safe-area-inset-top)) 0.75rem calc(0.5rem + env(safe-area-inset-bottom));
    overflow: hidden;
}

.top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;
}

.who {
    display: grid;
}

.muted {
    color: var(--text-muted);
    font-size: 0.85rem;
}

.timeline {
    min-height: 0;
    overflow-y: auto;
    overscroll-behavior: contain;
    display: grid;
    align-content: start;
    gap: 0.75rem;
}

.bottom {
    display: grid;
    gap: 0.5rem;
}

.nav {
    display: grid;
    grid-template-columns: 1fr auto 1fr 1fr;
    align-items: center;
    gap: 0.5rem;
}

.nav button {
    min-height: 3rem;
}

.age {
    border-radius: 999px;
    padding-inline: 1.5rem;
}

.row {
    display: flex;
    gap: 0.5rem;
}

.over {
    font-family: var(--font-serif);
    font-size: 1.2rem;
}
</style>