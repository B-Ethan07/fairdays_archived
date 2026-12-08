import type { Rng } from "../core/rng";
import { randInt, weightedPick } from "../core/rng";
import { getCulture } from "./world";
import type { CultureId } from "./names";

export type HairColor = "black" | "brown" | "chestnut" | "blond" | "red";
export type EyeColor = "brown" | "blue" | "green" | "hazel" | "grey";
export type SkinTone = "pale" | "fair" | "olive" | "tanned" | "brown" | "dark";

export interface Appearance {
  hair: HairColor;
  eyes: EyeColor;
  skin: SkinTone;
}

/** Profil typé des traits d'une culture (paires [valeur, poids]). */
export interface Profile {
  hair: [HairColor, number][];
  eyes: [EyeColor, number][];
  skin: [SkinTone, number][];
}

/**
 * world.json est lu comme des chaînes génériques (cf. world.ts) ; on fixe ici
 * le type des valeurs connues. Si world.json contient une valeur inconnue,
 * le test "les valeurs du profil existent" (appearance.test.ts) échoue.
 */
export const profileOf = (culture: CultureId): Profile =>
  getCulture(culture).appearance as unknown as Profile;

function draw<T>(rng: Rng, weighted: [T, number][]): T {
  return weightedPick(rng, weighted, (entry) => entry[1])[0];
}

/** Apparence tirée dans le profil d'une culture (parents et fratrie). */
export function randomAppearance(rng: Rng, profile: Profile): Appearance {
  return {
    hair: draw(rng, profile.hair),
    eyes: draw(rng, profile.eyes),
    skin: draw(rng, profile.skin),
  };
}

/** 45 % père, 45 % mère, 10 % variation tirée dans le profil de la culture. */
function pick<T>(rng: Rng, father: T, mother: T, random: T): T {
  const roll = randInt(rng, 0, 99);
  if (roll <= 44) return father;
  if (roll <= 89) return mother;
  return random;
}

export function inheritAppearance(
  rng: Rng,
  father: Appearance,
  mother: Appearance,
  profile: Profile,
): Appearance {
  const random = randomAppearance(rng, profile);
  return {
    hair: pick(rng, father.hair, mother.hair, random.hair),
    eyes: pick(rng, father.eyes, mother.eyes, random.eyes),
    skin: pick(rng, father.skin, mother.skin, random.skin),
  };
}
