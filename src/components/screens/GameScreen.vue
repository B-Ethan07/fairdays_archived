<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { availableActivities } from "../../engine";
import { useGameStore } from "../../stores/game";
import LocaleSwitcher from "../LocaleSwitcher.vue";
import ActionPanel from "../game/ActionPanel.vue";
import CharacterSheet from "../game/CharacterSheet.vue";
import ChoicePanel from "../game/ChoicePanel.vue";
import FamilyPanel from "../game/FamilyPanel.vue";
import LifeLog from "../game/LifeLog.vue";
import StatsPanel from "../game/StatsPanel.vue";

const { t } = useI18n();
const store = useGameStore();

const activities = computed(() => (store.game ? availableActivities(store.game) : []));

/** Le panneau d'actions n'est affiché que quand on peut avancer d'une année. */
const canAct = computed(() => !store.pendingDef && !store.over);
</script>

<template>
    <main v-if="store.game" class="game">
        <header class="bar">
            <LocaleSwitcher />
            <button @click="store.goHome()">{{ t("ui.new_game") }}</button>
        </header>

        <div class="layout">
            <aside class="col">
                <StatsPanel :character="store.game.player" />
                <details class="card">
                    <summary>{{ t("character_sheet.title") }}</summary>
                    <CharacterSheet :character="store.game.player" />
                </details>
            </aside>

            <div class="col">
                <ChoicePanel v-if="store.pendingDef" :def="store.pendingDef" :choices="store.choices"
                    @choose="store.choose" />
                <p v-else-if="store.over" class="card over">{{ t("ui.game_over") }}</p>

                <LifeLog :years="store.years" />
            </div>

            <aside class="col">
                <FamilyPanel :character="store.game.player" />
                <!-- v-show et non v-if : le composant reste monté, donc les cases cochées sont conservées -->
                <ActionPanel v-show="canAct" :activities="activities" :can-train="store.canTrain"
                    :can-work-hard="store.canWorkHard" :can-study-hard="store.canStudyHard" @advance="store.advance" />
            </aside>
        </div>
    </main>
</template>

<style scoped>
.game {
    max-width: 80rem;
    margin: 0 auto;
    padding: 1rem;
}

.bar {
    display: flex;
    justify-content: flex-end;
    gap: 0.5rem;
    margin-bottom: 1rem;
}

.layout {
    display: grid;
    gap: 1rem;
    grid-template-columns: 1fr;
    align-items: start;
}

.col {
    display: grid;
    gap: 1rem;
}

.over {
    font-family: var(--font-serif);
    font-size: 1.2rem;
}

@media (min-width: 64rem) {
    .layout {
        grid-template-columns: 18rem 1fr 18rem;
    }
}
</style>
