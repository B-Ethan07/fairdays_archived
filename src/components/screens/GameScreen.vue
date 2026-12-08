<script setup lang="ts">
import { useMediaQuery } from "../../composables/useMediaQuery";
import { useGameStore } from "../../stores/game";
import EventModal from "../game/EventModal.vue";
import GameOverModal from "../game/GameOverModal.vue";
import GameDesktop from "./GameDesktop.vue";
import GameMobile from "./GameMobile.vue";

const store = useGameStore();
// Même seuil que l'ancien layout 3 colonnes.
const isDesktop = useMediaQuery("(min-width: 64rem)");
</script>

<template>
    <template v-if="store.game">
        <GameDesktop v-if="isDesktop" />
        <GameMobile v-else />
        <!-- Modals partagées : mêmes comportements sur les deux interfaces -->
        <EventModal />
        <GameOverModal />
    </template>
</template>