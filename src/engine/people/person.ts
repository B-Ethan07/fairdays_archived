import type { Rng } from "../core/rng";
import { randBool } from "../core/rng";
import { randomFirstName, type CultureId, type Gender } from "../world/names";
import type { Appearance } from "../world/appearance";
import type { Stats } from "../core/stats";

export interface Person {
  name: string;
  gender: Gender;
  age: number;
  alive: boolean;
  appearance: Appearance;
  /** Stats d'adulte, utilisées pour l'hérédité. Présentes seulement chez les parents. */
  stats?: Stats;
}

export function newPerson(
  rng: Rng,
  culture: CultureId,
  gender: Gender,
  age: number,
  appearance: Appearance,
): Person {
  return {
    name: randomFirstName(rng, culture, gender),
    gender,
    age,
    alive: true,
    appearance,
  };
}

/** Chance de mourir cette année, selon l'âge. */
export function deathChance(age: number): number {
  if (age <= 4) return 0.06;
  if (age <= 14) return 0.012;
  if (age <= 39) return 0.008;
  if (age <= 54) return 0.02;
  if (age <= 64) return 0.05;
  if (age <= 74) return 0.12;
  return 0.25;
}

/**
 * Fait vieillir d'un an et tire la mort. Renvoie true si la personne meurt.
 * Modifie `person` (les entités sont mutables, les stats ne le sont pas).
 */
export function ageOneYear(
  person: Person,
  rng: Rng,
  deathFactor: number,
): boolean {
  if (!person.alive) return false;
  person.age += 1;
  const chance = Math.min(
    1,
    Math.max(0, deathChance(person.age) * deathFactor),
  );
  if (randBool(rng, chance)) {
    person.alive = false;
    return true;
  }
  return false;
}
