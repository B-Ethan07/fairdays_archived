import { defineStore } from "pinia";
import { computed, ref, watch } from "vue";
import {
  availableActivities,
  canStudyHard as studyPossible,
  canTrain as trainPossible,
  canWorkHard as workPossible,
  createGame,
  isOver,
  mulberry32,
  nextYear,
  pendingChoices,
  pendingEventDef,
  resolveEventChoice,
  familyOf,
  interact as interactWith,
  type PersonId,
  type Game,
  type LifeLog,
  type Stat,
} from "../engine";

/** Générateur propre à l'onglet : une nouvelle partie n'est pas reproductible. */
const rng = mulberry32((Math.random() * 2 ** 32) >>> 0);

export type Screen = "home" | "birth" | "game";

export interface YearEntry {
  age: number;
  money: number;
  logs: LifeLog[];
}

/** Choix du joueur pour la prochaine année. */
export interface YearPlan {
  training: Stat | null;
  activity: string | null;
  workHard: boolean;
  studyHard: boolean;
}

export const SPEEDS = [1, 2, 4] as const;
export type Speed = (typeof SPEEDS)[number];

/** Délai entre deux années en mode auto, à la vitesse x1. */
const BASE_DELAY_MS = 1500;
export const RECENT_ACTIVITIES_MAX = 4;

const emptyPlan = (): YearPlan => ({
  training: null,
  activity: null,
  workHard: false,
  studyHard: false,
});

export const useGameStore = defineStore("game", () => {
  const screen = ref<Screen>("home");
  const game = ref<Game | null>(null);
  const years = ref<YearEntry[]>([]);

  const plan = ref<YearPlan>(emptyPlan());
  /** Dernières activités jouées, la plus récente en premier (raccourcis). */
  const recentActivities = ref<string[]>([]);

  const auto = ref(false);
  const speed = ref<Speed>(1);
  let timer: ReturnType<typeof setTimeout> | null = null;

  // --- Lectures -------------------------------------------------------------

  const over = computed(() => game.value !== null && isOver(game.value));
  const pendingDef = computed(() =>
    game.value ? pendingEventDef(game.value) : undefined,
  );
  const choices = computed(() =>
    game.value ? pendingChoices(game.value) : [],
  );
  const activities = computed(() =>
    game.value ? availableActivities(game.value) : [],
  );
  const family = computed(() =>
    game.value ? familyOf(game.value.people, game.value.player.person) : null,
  );
  const canTrain = computed(
    () => game.value !== null && trainPossible(game.value),
  );
  const canWorkHard = computed(
    () => game.value !== null && workPossible(game.value),
  );
  const canStudyHard = computed(
    () => game.value !== null && studyPossible(game.value),
  );

  /** Une année peut être jouée (ni fin de partie, ni événement en attente). */
  const canAdvance = computed(
    () => game.value !== null && !over.value && pendingDef.value === undefined,
  );
  /** Le bouton « Advance » n'est actif qu'en pause. */
  const canAdvanceManually = computed(() => canAdvance.value && !auto.value);
  const delayMs = computed(() => BASE_DELAY_MS / speed.value);

  // Un bouton « dur » ne reste enfoncé que s'il est encore disponible.
  watch(canWorkHard, (ok) => {
    if (!ok) plan.value.workHard = false;
  });
  watch(canStudyHard, (ok) => {
    if (!ok) plan.value.studyHard = false;
  });

  // --- Navigation -----------------------------------------------------------

  function resetSession() {
    pause();
    plan.value = emptyPlan();
    recentActivities.value = [];
    years.value = [];
  }

  /** Accueil -> Naissance : le personnage est tiré, le joueur découvre son acte de naissance. */
  function startBirth() {
    resetSession();
    game.value = createGame(rng);
    screen.value = "birth";
  }

  /** Naissance -> Jeu. */
  function beginLife() {
    if (game.value) screen.value = "game";
  }

  /** Abandonne la partie en cours et revient à l'accueil. */
  function goHome() {
    resetSession();
    game.value = null;
    screen.value = "home";
  }

  // --- Plan de l'année ------------------------------------------------------

  /** Entraînement et activité s'excluent : choisir l'un efface l'autre. */
  function setTraining(stat: Stat | null) {
    plan.value.training = stat;
    if (stat) plan.value.activity = null;
  }

  function setActivity(id: string | null) {
    plan.value.activity = id;
    if (id) plan.value.training = null;
  }

  function toggleWorkHard() {
    plan.value.workHard = !plan.value.workHard;
  }

  function toggleStudyHard() {
    plan.value.studyHard = !plan.value.studyHard;
  }

  function rememberActivity(id: string) {
    recentActivities.value = [
      id,
      ...recentActivities.value.filter((x) => x !== id),
    ].slice(0, RECENT_ACTIVITIES_MAX);
  }

  // --- Partie ---------------------------------------------------------------

  /** Joue une année avec le plan courant. Entraînement et activité sont ponctuels. */
  function step() {
    const g = game.value;
    if (!g || isOver(g) || g.pendingEvent !== null) return;

    const { training, activity, workHard, studyHard } = plan.value;
    const logs = nextYear(g, rng, {
      training: training ?? undefined,
      activity: activity ?? undefined,
      workHard: workHard && workPossible(g),
      studyHard: studyHard && studyPossible(g),
    });
    years.value.push({ age: g.player.person.age, money: g.player.money, logs });

    if (activity) rememberActivity(activity);
    plan.value.training = null;
    plan.value.activity = null;
  }

  /** Avance manuelle (mode pause uniquement). */
  function advance() {
    if (auto.value) return;
    step();
  }

  function record(log: LifeLog) {
    const g = game.value;
    if (!g) return;
    const last = years.value.at(-1);
    if (last) last.logs.push(log);
    else
      years.value.push({
        age: g.player.person.age,
        money: g.player.money,
        logs: [log],
      });
  }

  /** Le résultat du choix s'ajoute à la dernière année du journal. L'auto ne reprend pas. */
  function choose(index: number) {
    const g = game.value;
    if (!g || g.pendingEvent === null) return;
    const log = resolveEventChoice(g, rng, index);
    record(log);
  }

  function interact(personId: PersonId, interactionId: string) {
    const g = game.value;
    if (!g) return;
    const log = interactWith(g, rng, personId, interactionId);
    if (log) record(log);
  }

  // --- Mode auto ------------------------------------------------------------
  // Chaîne de setTimeout (et non setInterval) : pas de chevauchement si une année est lente.

  function clearTimer() {
    if (timer !== null) clearTimeout(timer);
    timer = null;
  }

  function schedule() {
    clearTimer();
    timer = setTimeout(tick, delayMs.value);
  }

  function tick() {
    step();
    // Événement à choix ou mort : on repasse en pause.
    if (canAdvance.value) schedule();
    else pause();
  }

  function play() {
    if (!canAdvance.value) return;
    auto.value = true;
    schedule();
  }

  function pause() {
    auto.value = false;
    clearTimer();
  }

  function toggleAuto() {
    if (auto.value) pause();
    else play();
  }

  function setSpeed(value: Speed) {
    speed.value = value;
    if (auto.value) schedule();
  }

  return {
    screen,
    game,
    years,
    plan,
    recentActivities,
    auto,
    speed,
    over,
    pendingDef,
    choices,
    activities,
    family,
    canTrain,
    canWorkHard,
    canStudyHard,
    canAdvance,
    canAdvanceManually,
    delayMs,
    startBirth,
    beginLife,
    goHome,
    setTraining,
    setActivity,
    toggleWorkHard,
    toggleStudyHard,
    advance,
    choose,
    interact,
    play,
    pause,
    toggleAuto,
    setSpeed,
  };
});
