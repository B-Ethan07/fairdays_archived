<script setup lang="ts">
import { useI18n } from "vue-i18n";
import { useGameStore } from "../../stores/game";
import LocaleSwitcher from "../LocaleSwitcher.vue";
import ActionPanel from "../game/ActionPanel.vue";
import CharacterSheet from "../game/CharacterSheet.vue";
import EventModal from "../game/EventModal.vue";
import FamilyPanel from "../game/FamilyPanel.vue";
import GameOverModal from "../game/GameOverModal.vue";
import LifeLog from "../game/LifeLog.vue";
import StatsPanel from "../game/StatsPanel.vue";

const { t } = useI18n();
const store = useGameStore();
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
                <p v-if="store.over" class="card over">{{ t("ui.game_over") }}</p>
                <LifeLog :years="store.years" />
            </div>

            <aside class="col">
                <FamilyPanel :character="store.game.player" />
                <ActionPanel />
            </aside>
        </div>

        <EventModal />
        <GameOverModal />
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
