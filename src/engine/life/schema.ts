import { STATS, type Stat } from "../core/stats";
import type { Level } from "./career";
import type { Payer, Stage } from "./education";

// --- Types ------------------------------------------------------------------

export type SimpleCondition =
  | "married"
  | "not_married"
  | "has_sibling"
  | "apprenticed"
  | "not_apprenticed"
  | "graduated"
  | "not_graduated"
  | "has_career"
  | "no_career"
  | "not_in_school"
  | "has_track_choice"
  | "friends_below_max"
  | "can_study";

export type Condition =
  | { kind: SimpleCondition }
  | {
      kind:
        | "money_min"
        | "health_below"
        | "reputation_min"
        | "family_estate_min"
        | "family_estate_below";
      value: number;
    }
  | { kind: "stat_at_least" | "stat_below"; stat: Stat; value: number }
  | {
      kind: "class_in" | "culture_in" | "career_in" | "career_not_in";
      ids: string[];
    }
  | { kind: "has_flag" | "not_flag"; flag: string }
  | { kind: "in_stage"; stage: Stage }
  | { kind: "diploma"; filiere: string; level: Level }
  | {
      kind: "track_open" | "not_on_track" | "can_start_university";
      filiere: string;
    }
  | { kind: "can_enter"; career: string };

export type SimpleEffect =
  | "marry"
  | "apprentice"
  | "graduate"
  | "quit_career"
  | "leave_school"
  | "befriend"
  | "end_friendship";

export type Effect =
  | {
      kind: "health" | "money" | "reputation" | "family_estate" | "bond";
      amount: number;
    }
  | { kind: "stat"; stat: Stat; amount: number }
  | { kind: "set_flag" | "clear_flag"; flag: string }
  | { kind: SimpleEffect }
  | { kind: "start_career"; career: string }
  | { kind: "choose_track" | "start_university"; filiere: string }
  | { kind: "tuition"; payer: Payer; amount: number }
  | { kind: "friend_made"; name: string };

export interface Outcome {
  weight: number;
  effects: Effect[];
}

export interface Choice {
  id: string;
  requires: Condition[];
  outcomes: Outcome[];
}

export interface EventDef {
  id: string;
  weight: number;
  minAge: number;
  maxAge: number | null;
  cooldown: number;
  once: boolean;
  forced: boolean;
  conditions: Condition[];
  /** Événement passif : résultats directs. Vide si `choices` n'est pas vide. */
  outcomes: Outcome[];
  choices: Choice[];
}

// --- Lecture ----------------------------------------------------------------

type Json = Record<string, unknown>;

function fail(message: string): never {
  throw new Error(`données d'événement invalides : ${message}`);
}

const isObject = (v: unknown): v is Json =>
  typeof v === "object" && v !== null && !Array.isArray(v);

function expectObject(v: unknown, what: string): Json {
  if (!isObject(v)) fail(`${what} attendu, reçu ${JSON.stringify(v)}`);
  return v;
}

function asNumber(v: unknown): number {
  if (typeof v !== "number") fail(`nombre attendu, reçu ${JSON.stringify(v)}`);
  return v;
}

function asString(v: unknown): string {
  if (typeof v !== "string") fail(`texte attendu, reçu ${JSON.stringify(v)}`);
  return v;
}

function asStat(v: unknown): Stat {
  const id = asString(v).toLowerCase();
  if (!(STATS as readonly string[]).includes(id)) fail(`stat inconnu : ${id}`);
  return id as Stat;
}

function asLevel(v: unknown): Level {
  if (v !== 1 && v !== 2) fail(`niveau de diplôme invalide : ${String(v)}`);
  return v as Level;
}

function asStage(v: unknown): Stage {
  const stages = ["primary", "secondary", "university"];
  if (typeof v !== "string" || !stages.includes(v))
    fail(`étape inconnue : ${String(v)}`);
  return v as Stage;
}

function list(v: unknown): unknown[] {
  if (v === undefined) return [];
  if (!Array.isArray(v)) fail(`liste attendue, reçu ${JSON.stringify(v)}`);
  return v as unknown[];
}

const numberOr = (v: unknown, fallback: number): number =>
  v === undefined ? fallback : asNumber(v);

/** Lit une paire JSON `[stat, valeur]`. */
function pair(v: unknown): [unknown, unknown] {
  if (!Array.isArray(v) || v.length !== 2)
    fail(`paire attendue, reçu ${JSON.stringify(v)}`);
  return [v[0], v[1]];
}

/** Lit un objet à une seule clé : `{ "stat_below": [...] }`. */
function single(v: unknown, what: string): [string, unknown] {
  const obj = expectObject(v, what);
  const keys = Object.keys(obj);
  if (keys.length !== 1) fail(`${what} : une seule clé attendue`);
  return [keys[0], obj[keys[0]]];
}

const SIMPLE_CONDITIONS: readonly string[] = [
  "married",
  "not_married",
  "has_sibling",
  "apprenticed",
  "not_apprenticed",
  "graduated",
  "not_graduated",
  "has_career",
  "no_career",
  "not_in_school",
  "has_track_choice",
  "can_study",
  "friends_below_max",
];

const SIMPLE_EFFECTS: readonly string[] = [
  "marry",
  "apprentice",
  "graduate",
  "quit_career",
  "leave_school",
  "befriend",
  "end_friendship",
];

export function parseCondition(raw: unknown): Condition {
  if (typeof raw === "string") {
    if (!SIMPLE_CONDITIONS.includes(raw)) fail(`condition inconnue : ${raw}`);
    return { kind: raw as SimpleCondition };
  }
  const [key, arg] = single(raw, "condition");
  switch (key) {
    case "money_min":
    case "health_below":
    case "reputation_min":
    case "family_estate_min":
    case "family_estate_below":
      return { kind: key as "money_min", value: asNumber(arg) };
    case "stat_at_least":
    case "stat_below": {
      const [stat, value] = pair(arg);
      return {
        kind: key as "stat_below",
        stat: asStat(stat),
        value: asNumber(value),
      };
    }
    case "class_in":
    case "culture_in":
    case "career_in":
    case "career_not_in":
      return { kind: key as "class_in", ids: list(arg).map(asString) };
    case "has_flag":
    case "not_flag":
      return { kind: key as "has_flag", flag: asString(arg) };
    case "in_stage":
      return { kind: "in_stage", stage: asStage(arg) };
    case "diploma": {
      const [filiere, level] = pair(arg);
      return {
        kind: "diploma",
        filiere: asString(filiere),
        level: asLevel(level),
      };
    }
    case "track_open":
    case "not_on_track":
    case "can_start_university":
      return { kind: key as "track_open", filiere: asString(arg) };
    case "can_enter":
      return { kind: "can_enter", career: asString(arg) };
    default:
      return fail(`condition inconnue : ${key}`);
  }
}

export function parseEffect(raw: unknown): Effect {
  if (typeof raw === "string") {
    if (!SIMPLE_EFFECTS.includes(raw)) fail(`effet inconnu : ${raw}`);
    return { kind: raw as SimpleEffect };
  }
  const [key, arg] = single(raw, "effet");
  switch (key) {
    case "health":
    case "money":
    case "bond":
    case "reputation":
    case "family_estate":
      return { kind: key, amount: asNumber(arg) };
    case "stat": {
      const [stat, amount] = pair(arg);
      return { kind: "stat", stat: asStat(stat), amount: asNumber(amount) };
    }
    case "set_flag":
    case "clear_flag":
      return { kind: key as "set_flag", flag: asString(arg) };
    case "start_career":
      return { kind: "start_career", career: asString(arg) };
    case "choose_track":
    case "start_university":
      return { kind: key as "choose_track", filiere: asString(arg) };
    default:
      // `tuition` est volontairement absent : il est produit par le moteur.
      return fail(`effet inconnu : ${key}`);
  }
}

function checkOutcomes(where: string, outcomes: Outcome[]): void {
  if (outcomes.length === 0) fail(`${where} : aucun résultat`);
  if (outcomes.reduce((sum, o) => sum + o.weight, 0) <= 0) {
    fail(`${where} : somme des poids nulle`);
  }
}

function parseOutcome(raw: unknown): Outcome {
  const r = expectObject(raw, "résultat");
  return {
    weight: numberOr(r.weight, 100),
    effects: list(r.effects).map(parseEffect),
  };
}

function parseChoice(raw: unknown): Choice {
  const r = expectObject(raw, "choix");
  const id = asString(r.id);
  const outcomes = list(r.outcomes).map(parseOutcome);
  checkOutcomes(`choix ${id}`, outcomes);
  return {
    id,
    requires: list(r.requires).map(parseCondition),
    outcomes,
  };
}

export function parseEventDef(raw: unknown): EventDef {
  const r = expectObject(raw, "événement");
  const id = asString(r.id);
  const choices = list(r.choices).map(parseChoice);
  const outcomes = list(r.outcomes).map(parseOutcome);
  const forced = r.forced === true;
  const weight = numberOr(r.weight, 1);

  if (choices.length > 0 && outcomes.length > 0)
    fail(`${id} : choix ET résultats directs`);
  if (choices.length === 0) checkOutcomes(id, outcomes);
  if (weight <= 0 && !forced) fail(`${id} : poids nul`);

  const ids = choices.map((c) => c.id);
  if (new Set(ids).size !== ids.length) fail(`${id} : choix en double`);

  return {
    id,
    weight,
    minAge: numberOr(r.min_age, 0),
    maxAge: r.max_age === undefined ? null : asNumber(r.max_age),
    cooldown: numberOr(r.cooldown, 0),
    once: r.once === true,
    forced,
    conditions: list(r.conditions).map(parseCondition),
    outcomes,
    choices,
  };
}

/** Lit plusieurs fichiers d'événements et vérifie que les ids sont uniques. */
export function loadEventDefs(files: unknown[]): EventDef[] {
  const defs = files.flatMap((file) => {
    if (!Array.isArray(file))
      fail("un fichier d'événements doit contenir un tableau");
    return (file as unknown[]).map(parseEventDef);
  });
  const seen = new Set<string>();
  for (const def of defs) {
    if (seen.has(def.id)) fail(`id en double : ${def.id}`);
    seen.add(def.id);
  }
  return defs;
}
