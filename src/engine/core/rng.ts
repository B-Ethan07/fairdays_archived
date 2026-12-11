/** Générateur à graine : même graine, même partie. Renvoie un nombre dans [0, 1). */
export type Rng = () => number;

export function mulberry32(seed: number): Rng {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** Identifiant court tiré du générateur (reproductible avec la graine). */
export const randomId = (rng: Rng): string =>
  Math.floor(rng() * 36 ** 8)
    .toString(36)
    .padStart(8, "0");

/** Entier entre min et max inclus. */
export const randInt = (rng: Rng, min: number, max: number): number =>
  min + Math.floor(rng() * (max - min + 1));

export const randBool = (rng: Rng, p: number): boolean => rng() < p;

/** Tirage pondéré. Les poids à 0 ne sont jamais tirés. */
export function weightedPick<T>(
  rng: Rng,
  items: readonly T[],
  weight: (item: T) => number,
): T {
  const total = items.reduce((sum, item) => sum + weight(item), 0);
  if (total <= 0) throw new Error("la somme des poids doit être positive");
  let roll = rng() * total;
  for (const item of items) {
    roll -= weight(item);
    if (roll < 0) return item;
  }
  return items[items.length - 1];
}

/**
 * Arrondi comme Rust `f32::round` (demi vers l'extérieur).
 * `Math.round` arrondit -2.5 à -2, Rust à -3 : sans ça, les résultats divergent.
 */
export const roundHalfAway = (x: number): number =>
  Math.sign(x) * Math.round(Math.abs(x));

/** Élément tiré uniformément au hasard. */
export const pickOne = <T>(rng: Rng, items: readonly T[]): T =>
  items[randInt(rng, 0, items.length - 1)];
