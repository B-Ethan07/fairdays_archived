<script setup lang="ts">
import { watchEffect } from "vue";
import BirthScreen from "./components/screens/BirthScreen.vue";
import GameScreen from "./components/screens/GameScreen.vue";
import HomeScreen from "./components/screens/HomeScreen.vue";
import { useGameStore } from "./stores/game";

const store = useGameStore();

// Le thème suit la culture du personnage ; sans partie, accent par défaut (tokens.css).
watchEffect(() => {
  const culture = store.game?.player.culture;
  const root = document.documentElement;
  if (culture) root.dataset.culture = culture;
  else delete root.dataset.culture;
});
</script>

<template>
  <HomeScreen v-if="store.screen === 'home'" />
  <BirthScreen v-else-if="store.screen === 'birth'" />
  <GameScreen v-else />
</template>