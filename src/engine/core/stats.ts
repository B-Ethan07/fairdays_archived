import type { Rng } from "./rng";
import { randInt, randBool, roundHalfAway } from "./rng";

export const STATS = [
  "physical",
  "looks",
  "intellect",
  "charisma",
  "magic",
] as const;
export type Stat = (typeof STATS)[number];
export type Stats = Record<Stat, number>;
export type Bonus = Record<Stat, number>;

export const STAT_MIN = 0;
export const STAT_MAX = 100;
export const STAT_DEFAULT = 50;
export const BASE_MIN = 30;
export const BASE_MAX = 70;
export const BIRTH_MIN = 5;
export const BIRTH_MAX = 20;
export const BIRTH_MAGIC_MIN = 5;
export const BIRTH_MAGIC_MAX = 15;
const GENETIC_MAX_SHIFT = 10;
const MAGIC_HEREDITY = 0.004;

export const clampStat = (v: number): number =>
  Math.min(STAT_MAX, Math.max(STAT_MIN, v));

/** Construit des stats à partir d'une fonction. Les valeurs sont bornées. */
export function statsFrom(fn: (stat: Stat) => number): Stats {
  return {
    physical: clampStat(fn("physical")),
    looks: clampStat(fn("looks")),
    intellect: clampStat(fn("intellect")),
    charisma: clampStat(fn("charisma")),
    magic: clampStat(fn("magic")),
  };
}

export const uniformStats = (value: number): Stats => statsFrom(() => value);

export const defaultStats = (): Stats => uniformStats(STAT_DEFAULT);

/** Ajoute (ou retire) puis borne. Renvoie un nouvel objet, n'Mute pas. */
export function addStat(stats: Stats, stat: Stat, delta: number): Stats {
  return { ...stats, [stat]: clampStat(stats[stat] + delta) };
}

/** Multiplicateur de mortalité selon le Physique : 1,5 à 0, 1,0 à 50, 0,5 à 100. */
export const deathFactor = (stats: Stats): number => 1.5 - stats.physical / 100;

/** Stats d'un adulte (parents). */
export function adultStats(rng: Rng, bonus: Bonus, magicChance: number): Stats {
  return statsFrom((stat) => {
    if (
      stat === "magic" &&
      !randBool(rng, Math.min(1, Math.max(0, magicChance)))
    ) {
      return 0;
    }
    const base = randInt(rng, BASE_MIN, BASE_MAX);
    return roundHalfAway(base * bonus[stat]);
  });
}

const geneticShift = (parentAvg: number): number =>
  ((parentAvg - 50) / 50) * GENETIC_MAX_SHIFT;

/** Stats à la naissance. `parents` = None côté Rust, `undefined` ici. */
export function newbornStats(
  rng: Rng,
  bonus: Bonus,
  magicChance: number,
  parents?: { father: Stats; mother: Stats },
): Stats {
  const parentAvg = (stat: Stat): number | undefined =>
    parents ? (parents.father[stat] + parents.mother[stat]) / 2 : undefined;

  return statsFrom((stat) => {
    const avg = parentAvg(stat);
    const shift = avg === undefined ? 0 : geneticShift(avg);

    if (stat === "magic") {
      const heredity = (avg ?? 0) * MAGIC_HEREDITY;
      const chance = Math.min(1, Math.max(0, magicChance + heredity));
      if (!randBool(rng, chance)) return 0;
      const base = randInt(rng, BIRTH_MAGIC_MIN, BIRTH_MAGIC_MAX);
      return roundHalfAway(base * bonus[stat] + Math.max(shift, 0));
    }

    const base = randInt(rng, BIRTH_MIN, BIRTH_MAX);
    return roundHalfAway(base * bonus[stat] + shift);
  });
}
