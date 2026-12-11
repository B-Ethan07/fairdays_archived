<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { MAX_FRIENDS } from "../../engine/index.ts";
import { usePersonText } from "../../composables/usePersonText.ts";
import { useGameStore } from "../../stores/game.ts";
import { useSocialStore } from "../../stores/social.ts";
import PersonSheet from "./PersonSheet.vue";

const { t } = useI18n();
const game = useGameStore();
const social = useSocialStore();
const { shortLabel } = usePersonText();

/** Parents, conjoint, fratrie, enfants, puis amis. Les petits-enfants s'ouvrent depuis le profil de l'enfant. */
const people = computed(() => {
    const f = game.family;
    if (!f) return [];
    return [...f.parents, ...(f.spouse ? [f.spouse] : []), ...f.siblings, ...f.children, ...social.friends];
});
</script>

<template>
    <section v-if="game.family" class="card">
        <p class="status">
            {{ t("social.status", { left: social.interactionsLeft, friends: social.friends.length, max: MAX_FRIENDS })
            }}
        </p>
        <ul>
            <li v-for="p in people" :key="p.id">
                <button type="button" class="person" @click="social.openProfile(p.id)">
                    <span>{{ t(`social.tie.${social.tie(p)}`) }} · {{ shortLabel(p) }}</span>
                    <span class="bond">{{ social.bondOf(p) }}</span>
                </button>
            </li>
        </ul>
        <PersonSheet />
    </section>
</template>

<style scoped>
.status {
    margin: 0 0 0.75rem;
    color: var(--text-muted);
    font-size: 0.85rem;
}

ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 0.3rem;
}

.person {
    display: flex;
    justify-content: space-between;
    gap: 0.5rem;
    width: 100%;
    text-align: left;
}

.bond {
    font-family: var(--font-mono);
    color: var(--accent);
}
</style>