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
                <ActionPanel v-else-if="!store.over" :activities="activities" :can-train="store.canTrain"
                    :can-work-hard="store.canWorkHard" :can-study-hard="store.canStudyHard" @advance="store.advance" />
                <p v-else class="card over">{{ t("ui.game_over") }}</p>

                <LifeLog :years="store.years" />
            </div>

            <aside class="col">
                <FamilyPanel :character="store.game.player" />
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