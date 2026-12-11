import { randBool, randInt, weightedPick, type Rng } from "../core/rng";
import { addStat, deathFactor, type Stat } from "../core/stats";
import { bornLife, type Character } from "../people/character";
import { ageOneYear, type Person, type PersonId } from "../people/person";
import { performActivity } from "./activities";
import { applyOutcome } from "./effects";
import { availableChoices, eventDef, eventDefs, isAvailable } from "./events";
import {
  agePeople,
  INTERACTIONS_PER_YEAR,
  inherit,
  socialYear,
} from "./family";
import type { LifeLog } from "./log";
import type { EventDef } from "./schema";
import { WORK_MIN_AGE, isApprentice, yearly as careerYearly } from "./career";
import {
  inSchool,
  levelOf,
  studiesInYear,
  yearly as schoolYearly,
} from "./education";

export const TRAINING_MIN_AGE = 6;
const TRAINING_GAIN_MIN = 1;
const TRAINING_GAIN_MAX = 3;
/** Le joueur subit un quart de la mortalité normale. */
const PLAYER_MORTALITY_MULTIPLIER = 0.25;
const DEFAULT_EVENT_CHANCE = 0.4;

/**
 * État complet d'une partie. Ne contient que des données sérialisables :
 * `JSON.stringify(game)` suffit pour sauvegarder.
 */
export interface Game {
  player: Character;
  /** Tous les autres personnages, par id. Les liens (parents, conjoint) sont dans `Person`. */
  people: Record<PersonId, Person>;
  /** Amis du joueur (MAX_FRIENDS au plus), sous-ensemble de `people`. */
  friends: PersonId[];
  /** Personnes vues cette année : elles échappent à l'érosion. */
  socialized: PersonId[];
  /** Interactions restantes cette année. */
  interactionsLeft: number;
  /** Proximité (0–100) du joueur avec chaque personne de `people`. */
  bonds: Record<PersonId, number>;
  /** Id de l'événement à choix en attente de décision. */
  pendingEvent: string | null;
  flags: string[];
  /** Âge du joueur lors de la dernière occurrence de chaque événement. */
  eventHistory: Record<string, number>;
  eventChance: number;
}

export interface YearOptions {
  training?: Stat;
  activity?: string;
  workHard?: boolean;
  studyHard?: boolean;
}

export function createGame(rng: Rng): Game {
  const { player, people, bonds } = bornLife(rng);
  return {
    player,
    people,
    bonds,
    friends: [],
    socialized: [],
    interactionsLeft: INTERACTIONS_PER_YEAR,
    pendingEvent: null,
    flags: [],
    eventHistory: {},
    eventChance: DEFAULT_EVENT_CHANCE,
  };
}

export const isOver = (game: Game): boolean => !game.player.person.alive;

export function pendingEventDef(game: Game): EventDef | undefined {
  return game.pendingEvent === null ? undefined : eventDef(game.pendingEvent);
}

/** Choix proposés pour l'événement en attente. L'index passé à `resolveEventChoice` s'y rapporte. */
export function pendingChoices(game: Game) {
  const def = pendingEventDef(game);
  return def ? availableChoices(def, game) : [];
}

/** Avance d'un an et renvoie ce qui s'est passé. Le moteur n'affiche rien. */
export function nextYear(
  game: Game,
  rng: Rng,
  options: YearOptions = {},
): LifeLog[] {
  if (isOver(game)) return [];
  if (game.pendingEvent !== null && !pendingEventDef(game))
    game.pendingEvent = null;
  if (game.pendingEvent !== null) {
    throw new Error(
      "l'événement en attente doit être résolu avant de passer l'année",
    );
  }

  const log: LifeLog[] = [];
  const p = game.player;

  if (
    ageOneYear(
      p.person,
      rng,
      deathFactor(p.stats) * PLAYER_MORTALITY_MULTIPLIER,
    )
  ) {
    return [{ kind: "player_died", age: p.person.age }];
  }
  if (options.training) log.push(...train(game, rng, options.training));
  if (options.activity) {
    const entry = performActivity(game, rng, options.activity);
    if (entry) log.push(entry);
  }

  const school = schoolYearly(
    rng,
    p.education,
    p.stats,
    p.person.age,
    p.culture,
    options.studyHard ?? false,
  );
  p.stats = school.stats;
  log.push(
    ...school.events.map((event) => ({ kind: "education" as const, event })),
  );

  log.push(...workYear(game, rng, options.workHard ?? false));
  log.push(...agePeople(game, rng));
  log.push(...socialYear(game));
  log.push(...inherit(game));
  log.push(...rollLifeEvent(game, rng));
  return log;
}

/** Répond au choix `index` (parmi `pendingChoices`) et applique son résultat. */
export function resolveEventChoice(
  game: Game,
  rng: Rng,
  index: number,
): LifeLog {
  const def = pendingEventDef(game);
  if (!def) throw new Error("aucun événement en attente");
  const choice = pendingChoices(game)[index];
  if (!choice) throw new Error(`choix invalide : ${index}`);
  const log = applyOutcome(game, def.id, choice.id, choice.outcomes, rng);
  game.pendingEvent = null;
  return log;
}

// --- Étapes de l'année ------------------------------------------------------

function train(game: Game, rng: Rng, stat: Stat): LifeLog[] {
  const p = game.player;
  if (p.person.age < TRAINING_MIN_AGE) return [];
  const before = p.stats[stat];
  p.stats = addStat(
    p.stats,
    stat,
    randInt(rng, TRAINING_GAIN_MIN, TRAINING_GAIN_MAX),
  );
  const after = p.stats[stat];
  return after > before
    ? [{ kind: "stat_improved", stat, gain: after - before, value: after }]
    : [{ kind: "stat_at_max", stat }];
}

function workYear(game: Game, rng: Rng, workHard: boolean): LifeLog[] {
  const p = game.player;
  if (inSchool(p.education)) return [];
  const level = p.career.career ? levelOf(p.education, p.career.career) : 0;
  const events = careerYearly(
    rng,
    p.career,
    p.stats,
    p.person.age,
    workHard,
    level,
  );
  for (const e of events) {
    if (e.kind === "income" || e.kind === "apprentice_income")
      p.money += e.amount;
  }
  return events.map((event) => ({ kind: "career" as const, event }));
}

/**
 * Événement de vie de l'année. Un événement forcé passe avant le tirage au sort.
 * Passif : appliqué tout de suite. À choix : mis en attente.
 */
function rollLifeEvent(game: Game, rng: Rng): LifeLog[] {
  const defs = eventDefs();
  let chosen: EventDef | undefined = defs.find(
    (d) => d.forced && isAvailable(d, game),
  );

  if (!chosen && randBool(rng, clamp01(game.eventChance))) {
    const pool = defs.filter((d) => !d.forced && isAvailable(d, game));
    if (pool.length > 0) chosen = weightedPick(rng, pool, (d) => d.weight);
  }
  if (!chosen) return [];

  game.eventHistory[chosen.id] = game.player.person.age;
  if (chosen.choices.length === 0) {
    return [applyOutcome(game, chosen.id, null, chosen.outcomes, rng)];
  }
  game.pendingEvent = chosen.id;
  return [];
}

export const canTrain = (game: Game): boolean =>
  !isOver(game) && game.player.person.age + 1 >= TRAINING_MIN_AGE;

/** Le joueur pourra-t-il travailler dur l'année prochaine ? */
export const canWorkHard = (game: Game): boolean => {
  const p = game.player;
  return (
    !isOver(game) &&
    p.person.age + 1 >= WORK_MIN_AGE &&
    !isApprentice(p.career) &&
    !inSchool(p.education)
  );
};

/** Le joueur étudiera-t-il l'année prochaine ? */
export const canStudyHard = (game: Game): boolean =>
  !isOver(game) &&
  studiesInYear(game.player.education, game.player.person.age + 1);

const clamp01 = (v: number) => Math.min(1, Math.max(0, v));
