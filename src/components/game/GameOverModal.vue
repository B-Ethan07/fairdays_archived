<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { renderLog } from "../../i18n/render";
import { useGameStore } from "../../stores/game";
import BottomSheet from "../ui/BottomSheet.vue";

const { t } = useI18n();
const store = useGameStore();

// Fermable : le joueur peut relire son journal. Le message « Game over » reste affiché dans l'écran.
const open = ref(false);
watch(() => store.over, (over) => { open.value = over; }, { immediate: true });

const deathLine = computed(() => {
    const log = store.years.at(-1)?.logs.find((l) => l.kind === "player_died");
    return log ? renderLog(log, t) : "";
});
</script>

<template>
    <BottomSheet v-model="open" :title="t('ui.game_over')">
        <p v-if="deathLine" class="line">{{ deathLine }}</p>
        <button class="primary" @click="store.goHome()">{{ t("ui.new_game") }}</button>
    </BottomSheet>
</template>

<style scoped>
.line {
    margin: 0;
    font-family: var(--font-serif);
    font-size: 1.1rem;
}
</style>