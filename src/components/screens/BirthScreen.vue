<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { STATS, classData } from "../../engine";
import { useGameStore } from "../../stores/game";
import LocaleSwitcher from "../LocaleSwitcher.vue";
import { usePersonText } from "../../composables/usePersonText";

const { t } = useI18n();
const store = useGameStore();
const player = computed(() => store.game?.player ?? null);
const { describeLook, summary } = usePersonText();

const view = computed(() => {
    const p = player.value;
    const family = store.family;
    if (!p || !family) return null;
    const c = p.culture;
    // À la naissance : parents[0] = père, parents[1] = mère.
    const [father, mother] = family.parents;
    return {
        culture: c,
        name: p.person.name,
        parentage: t(`birth.parentage_${p.person.gender}`, {
            name: p.person.name,
            father: father.name,
            mother: mother.name,
        }),
        origin: t("lore.birth", { name: t(`cultures.${c}.name`), location: t(`cultures.${c}.location`) }),
        current: t("lore.birth_subculture", {
            name: t(`cultures.${c}.subcultures.${p.subculture}.name`),
            type: t(`cultures.${c}.subcultures.${p.subculture}.type`),
        }),
        temperament: t("lore.birth_trait", {
            text: t(`cultures.${c}.subcultures.${p.subculture}.trait_narrative`),
        }),
        status: t("birth.status", {
            class: t(`cultures.${c}.classes.${p.class}`),
            rank: classData(c, p.class).rank,
        }),
        estate: t("character_sheet.family_estate", { value: p.family.estate }),
        appearance: t("birth.appearance", { text: describeLook(p.person.appearance) }),
        parents: family.parents.map((x) =>
            t(x.gender === "male" ? "birth.father" : "birth.mother", { text: summary(x) }),
        ),
        siblings: family.siblings.map(summary),
        stats: STATS.map((s) => ({ id: s, name: t(`stats.${s}.name`), value: p.stats[s] })),
    };
});
</script>

<template>
    <main v-if="view" class="birth">
        <header class="bar">
            <LocaleSwitcher />
        </header>

        <article class="card certificate">
            <h2 class="band">{{ t("birth.title") }}</h2>

            <div class="body">
                <h1>{{ view.name }}</h1>
                <p class="lead">{{ view.parentage }}</p>

                <dl>
                    <div>
                        <dt>{{ view.origin }}</dt>
                        <dd>{{ view.current }}</dd>
                        <dd class="muted">{{ view.temperament }}</dd>
                    </div>
                    <div>
                        <dt>{{ view.status }}</dt>
                        <dd class="muted">{{ view.estate }}</dd>
                    </div>
                    <div>
                        <dt>{{ view.appearance }}</dt>
                        <dd v-for="(line, i) in view.parents" :key="i">{{ line }}</dd>
                    </div>
                    <div>
                        <dt>{{ t("birth.siblings") }}</dt>
                        <dd v-if="view.siblings.length === 0" class="muted">{{ t("birth.only_child") }}</dd>
                        <dd v-for="(line, i) in view.siblings" :key="i">
                            {{ t("birth.sibling_line", { text: line }) }}
                        </dd>
                    </div>
                </dl>

                <h3>{{ t("birth.stats") }}</h3>
                <ul class="stats">
                    <li v-for="s in view.stats" :key="s.id">
                        <span>{{ s.name }}</span>
                        <span class="bar-track"><span class="bar-fill" :style="{ width: s.value + '%' }" /></span>
                        <span class="value">{{ s.value }}</span>
                    </li>
                </ul>

                <footer class="actions">
                    <button @click="store.goHome()">{{ t("ui.back") }}</button>
                    <button class="primary" @click="store.beginLife()">{{ t("ui.begin_life") }}</button>
                </footer>
            </div>
        </article>
    </main>
</template>

<style scoped>
.birth {
    max-width: 42rem;
    margin: 0 auto;
    padding: 1rem 1rem 3rem;
}

.bar {
    display: flex;
    justify-content: flex-end;
    margin-bottom: 1rem;
}

.certificate {
    padding: 0;
    overflow: hidden;
}

.band {
    margin: 0;
    padding: 0.75rem 1.25rem;
    background: var(--accent);
    color: var(--accent-contrast);
    font-size: 1.1rem;
}

.body {
    padding: 1.25rem;
}

h1 {
    font-size: 2.5rem;
}

.lead {
    color: var(--text-muted);
    margin: 0.25rem 0 1.5rem;
}

dl {
    display: grid;
    gap: 1rem;
    margin: 0 0 1.5rem;
}

dt {
    font-weight: 600;
    color: var(--accent);
}

dd {
    margin: 0.15rem 0 0;
}

.muted {
    color: var(--text-muted);
    font-size: 0.9rem;
}

h3 {
    color: var(--text-muted);
    font-size: 0.8rem;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    margin-bottom: 0.5rem;
}

.stats {
    list-style: none;
    margin: 0 0 1.5rem;
    padding: 0;
    display: grid;
    gap: 0.4rem;
}

.stats li {
    display: grid;
    grid-template-columns: 7rem 1fr 2.5rem;
    align-items: center;
    gap: 0.75rem;
}

.bar-track {
    height: 0.5rem;
    background: var(--surface-2);
    border-radius: 999px;
    overflow: hidden;
}

.bar-fill {
    display: block;
    height: 100%;
    background: var(--accent);
}

.value {
    text-align: right;
    font-family: var(--font-mono);
}

.actions {
    display: flex;
    justify-content: flex-end;
    gap: 0.75rem;
}
</style>