<script setup lang="ts">
import { useI18n } from "vue-i18n";
import { useGameStore } from "../../stores/game";
import BottomSheet from "../ui/BottomSheet.vue";

const { t } = useI18n();
const store = useGameStore();
</script>

<template>
    <!-- Ouverte tant qu'un événement attend : impossible de la fermer sans choisir. -->
    <BottomSheet :model-value="store.pendingDef !== undefined" :dismissible="false">
        <template v-if="store.pendingDef">
            <p class="prompt">{{ t(`life.${store.pendingDef.id}.prompt`) }}</p>
            <button v-for="(c, i) in store.choices" :key="c.id" class="choice" @click="store.choose(i)">
                {{ t(`life.${store.pendingDef.id}.${c.id}.label`) }}
            </button>
        </template>
    </BottomSheet>
</template>

<style scoped>
.prompt {
    margin: 0;
    font-family: var(--font-serif);
    font-size: 1.1rem;
}

.choice {
    text-align: left;
}
</style>