<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { usePersonText } from "../../composables/usePersonText";
import { useGameStore } from "../../stores/game";
import { useSocialStore } from "../../stores/social";
import BottomSheet from "../ui/BottomSheet.vue";
import { MAX_FRIENDS } from "../../engine/index.ts";

const { t } = useI18n();
const game = useGameStore();
const social = useSocialStore();
const { summary, shortLabel } = usePersonText();

const open = computed({
    get: () => social.profile !== null,
    set: (value) => { if (!value) social.closeProfile(); },
});
</script>

<template>
    <BottomSheet v-model="open" :title="t('social.profile')">
        <template v-if="social.profile">
            <p class="line">{{ summary(social.profile.person) }}</p>

            <template v-if="social.profile.tie">
                <p class="muted">
                    {{ t(`social.tie.${social.profile.tie}`) }} · {{ t("social.bond", { value: social.profile.bond }) }}
                    · {{ t("social.status", {
                        left: social.interactionsLeft, friends: social.friends.length, max:
                    MAX_FRIENDS }) }}
                </p>
                <div class="actions">
                    <button v-for="i in social.profile.interactions" :key="i.def.id" type="button"
                        @click="game.interact(social.profile.person.id, i.def.id)">
                        {{ t(`life.${i.def.id}.label`) }}
                    </button>
                </div>
                <p v-if="social.interactionsLeft === 0" class="muted">{{ t("social.no_budget") }}</p>
            </template>

            <template v-if="social.profile.children.length > 0">
                <h4>{{ t("birth.children") }}</h4>
                <ul class="children">
                    <li v-for="c in social.profile.children" :key="c.id">
                        <button type="button" @click="social.openProfile(c.id)">{{ shortLabel(c) }}</button>
                    </li>
                </ul>
            </template>
        </template>
    </BottomSheet>
</template>

<style scoped>
.line {
    margin: 0;
}

.muted {
    margin: 0;
    color: var(--text-muted);
    font-size: 0.85rem;
}

.actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
}

h4 {
    margin: 0;
    color: var(--text-muted);
    font-size: 0.8rem;
    text-transform: uppercase;
    letter-spacing: 0.08em;
}

.children {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 0.3rem;
}

.children button {
    width: 100%;
    text-align: left;
}
</style>