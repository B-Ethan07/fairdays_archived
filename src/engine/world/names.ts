import type { Rng } from "../core/rng";
import { pickOne } from "../core/rng";
import { getCulture } from "./world";

export type Gender = "male" | "female";
export const GENDERS: readonly Gender[] = ["male", "female"];

/** Les cinq peuples. Doit correspondre aux ids de world.json (testé). */
export const CULTURES = [
  "atheria",
  "iron_khanate",
  "verridian_imperium",
  "azure_archipelago",
  "eldhor",
] as const;
export type CultureId = (typeof CULTURES)[number];

export const randomCulture = (rng: Rng): CultureId => pickOne(rng, CULTURES);
export const randomGender = (rng: Rng): Gender => pickOne(rng, GENDERS);

export function randomFirstName(
  rng: Rng,
  culture: CultureId,
  gender: Gender,
): string {
  const names = getCulture(culture).names;
  return pickOne(rng, gender === "male" ? names.male : names.female);
}

export function randomFamilyName(rng: Rng, culture: CultureId): string {
  return pickOne(rng, getCulture(culture).names.family);
}
