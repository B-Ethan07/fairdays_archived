import { defineStore } from "pinia";
import { computed, ref } from "vue";
import {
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
  type Game,
  type LifeLog,
  type YearOptions,
} from "../engine";

/** Générateur propre à l'onglet : une nouvelle partie n'est pas reproductible. */
const rng = mulberry32((Math.random() * 2 ** 32) >>> 0);

export interface YearEntry {
  age: number;
  money: number;
  logs: LifeLog[];
}

export const useGameStore = defineStore("game", () => {
  const game = ref<Game | null>(null);
  const years = ref<YearEntry[]>([]);

  const over = computed(() => game.value !== null && isOver(game.value));
  const pendingDef = computed(() =>
    game.value ? pendingEventDef(game.value) : undefined,
  );
  const choices = computed(() =>
    game.value ? pendingChoices(game.value) : [],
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

  function start() {
    game.value = createGame(rng);
    years.value = [];
  }

  function advance(options: YearOptions = {}) {
    const g = game.value;
    if (!g || isOver(g) || g.pendingEvent !== null) return;
    const logs = nextYear(g, rng, options);
    years.value.push({ age: g.player.person.age, money: g.player.money, logs });
  }

  /** Le résultat du choix s'ajoute à la dernière année du journal. */
  function choose(index: number) {
    const g = game.value;
    if (!g || g.pendingEvent === null) return;
    const log = resolveEventChoice(g, rng, index);
    years.value.at(-1)?.logs.push(log);
  }

  return {
    game,
    years,
    over,
    pendingDef,
    choices,
    canTrain,
    canWorkHard,
    canStudyHard,
    start,
    advance,
    choose,
  };
});
