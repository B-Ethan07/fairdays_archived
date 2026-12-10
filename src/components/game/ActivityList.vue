<script setup lang="ts">
import { useI18n } from "vue-i18n";
import { useGameStore } from "../../stores/game";

const emit = defineEmits<{ picked: [id: string] }>();

const { t } = useI18n();
const store = useGameStore();

function pick(id: string) {
    store.setActivity(id);
    emit("picked", id);
}
</script>

<template>
    <p v-if="store.activities.length === 0" class="muted">{{ t("ui.none") }}</p>
    <ul v-else class="list">
        <li v-for="a in store.activities" :key="a.id">
            <button type="button" :aria-pressed="store.plan.activity === a.id" @click="pick(a.id)">
                {{ t(`life.${a.id}.label`) }}
            </button>
        </li>
    </ul>
</template>

<style scoped>
.list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 0.4rem;
}

.list button {
    width: 100%;
    text-align: left;
}

.muted {
    margin: 0;
    color: var(--text-muted);
}
</style>