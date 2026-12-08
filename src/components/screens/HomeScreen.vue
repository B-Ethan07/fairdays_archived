<script setup lang="ts">
import { useI18n } from "vue-i18n";
import { CULTURES } from "../../engine";
import { useGameStore } from "../../stores/game";
import LocaleSwitcher from "../LocaleSwitcher.vue";

const { t } = useI18n();
const store = useGameStore();
</script>

<template>
    <main class="home">
        <header class="bar">
            <LocaleSwitcher />
        </header>

        <section class="hero">
            <h1>{{ t("lore.title") }}</h1>
            <p v-for="p in ['p1', 'p2', 'p3']" :key="p" class="intro">
                {{ t(`lore.intro.${p}`) }}
            </p>
        </section>

        <section class="peoples">
            <h2>{{ t("lore.peoples") }}</h2>
            <div class="grid">
                <!-- data-culture réattribue --accent localement : chaque carte a sa couleur -->
                <article v-for="c in CULTURES" :key="c" class="card people" :data-culture="c">
                    <h3>{{ t(`cultures.${c}.name`) }}</h3>
                    <p class="location">{{ t(`cultures.${c}.location`) }}</p>
                    <p>{{ t(`cultures.${c}.cultural_trait`) }}</p>
                    <p class="muted">{{ t("lore.culture.philosophy", { text: t(`cultures.${c}.philosophy`) }) }}</p>
                </article>
            </div>
        </section>

        <footer class="cta">
            <button class="primary" @click="store.startBirth()">{{ t("ui.be_born") }}</button>
        </footer>
    </main>
</template>

<style scoped>
.home {
    max-width: 64rem;
    margin: 0 auto;
    padding: 1rem 1.5rem 6rem;
}

.bar {
    display: flex;
    justify-content: flex-end;
}

.hero {
    margin: 3rem 0;
}

h1 {
    font-size: clamp(2.5rem, 7vw, 4.5rem);
    line-height: 1.05;
    margin-bottom: 1.5rem;
}

.intro {
    max-width: 42rem;
    font-size: 1.1rem;
    color: var(--text-muted);
}

.peoples h2 {
    color: var(--text-muted);
    font-size: 0.9rem;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    margin-bottom: 1rem;
}

.grid {
    display: grid;
    gap: 1rem;
    grid-template-columns: repeat(auto-fill, minmax(18rem, 1fr));
}

.people {
    border-top: 3px solid var(--accent);
}

.people h3 {
    color: var(--accent);
}

.location {
    font-family: var(--font-mono);
    font-size: 0.8rem;
    color: var(--text-muted);
    margin: 0.25rem 0 0.75rem;
}

.muted {
    color: var(--text-muted);
    font-size: 0.9rem;
}

.cta {
    position: fixed;
    inset: auto 0 0 0;
    display: flex;
    justify-content: center;
    padding: 1rem;
    background: linear-gradient(transparent, var(--bg) 60%);
}

.cta button {
    padding: 0.75rem 3rem;
    font-size: 1.1rem;
}
</style>