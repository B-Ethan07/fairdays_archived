import raw from "../data/world.json";
import { STATS, type Bonus, type Stat } from "../core/stats";

export interface Subculture {
  id: string;
  weight: number;
  initialBonus: Bonus;
  innateMagicChance: number;
}

export interface ClassData {
  id: string;
  weight: number;
  rank: number;
  income: number;
  estateMin: number;
  estateMax: number;
}

/** Paires [valeur, poids], valeurs en minuscules (ex. "black"). */
export type Weighted = [string, number][];

export interface AppearanceProfile {
  hair: Weighted;
  eyes: Weighted;
  skin: Weighted;
}

export interface CultureData {
  id: string;
  names: { male: string[]; female: string[]; family: string[] };
  appearance: AppearanceProfile;
  subcultures: Subculture[];
  classes: ClassData[];
}

export interface World {
  stats: { id: Stat; trainable: boolean }[];
  cultures: CultureData[];
}

// Forme exacte de world.json (snake_case), avant conversion.
interface RawWorld {
  stats: { id: Stat; trainable: boolean }[];
  cultures: {
    id: string;
    names: { male: string[]; female: string[]; family: string[] };
    appearance: {
      hair: [string, number][];
      eyes: [string, number][];
      skin: [string, number][];
    };
    subcultures: {
      id: string;
      weight: number;
      initial_bonus: Bonus;
      innate_magic_chance?: number;
    }[];
    classes: {
      id: string;
      weight: number;
      rank: number;
      income: number;
      estate_min: number;
      estate_max: number;
    }[];
  }[];
}

const lowerRows = (rows: [string, number][]): Weighted =>
  rows.map(([value, weight]) => [value.toLowerCase(), weight]);

function toWorld(data: RawWorld): World {
  return {
    stats: data.stats,
    cultures: data.cultures.map((c) => ({
      id: c.id,
      names: c.names,
      appearance: {
        hair: lowerRows(c.appearance.hair),
        eyes: lowerRows(c.appearance.eyes),
        skin: lowerRows(c.appearance.skin),
      },
      subcultures: c.subcultures.map((s) => ({
        id: s.id,
        weight: s.weight,
        initialBonus: s.initial_bonus,
        // Valeur par défaut, comme `default_innate_magic_chance` côté Rust.
        innateMagicChance: s.innate_magic_chance ?? 0.05,
      })),
      classes: c.classes.map((cl) => ({
        id: cl.id,
        weight: cl.weight,
        rank: cl.rank,
        income: cl.income,
        estateMin: cl.estate_min,
        estateMax: cl.estate_max,
      })),
    })),
  };
}

/** Vérifie les invariants de world.json. Lève une erreur au premier problème. */
export function validateWorld(world: World): void {
  const fail = (msg: string): never => {
    throw new Error(`world.json invalide : ${msg}`);
  };
  if (world.stats.length !== STATS.length) fail("nombre de stats");
  if (world.cultures.length === 0) fail("aucune culture");

  const seenNames = new Set<string>();
  for (const c of world.cultures) {
    if (c.subcultures.length === 0) fail(`${c.id} sans sous-culture`);
    if (c.classes.length === 0) fail(`${c.id} sans classe`);

    for (const s of c.subcultures) {
      for (const m of Object.values(s.initialBonus)) {
        if (!(m > 0 && m <= 3))
          fail(`${c.id}.${s.id} : bonus ${m} hors limites`);
      }
      if (!(s.innateMagicChance >= 0 && s.innateMagicChance <= 1)) {
        fail(`${c.id}.${s.id} : chance de magie hors limites`);
      }
      if (c.id === "eldhor" && s.innateMagicChance !== 1) {
        fail("eldhor doit avoir une magie innée à 1.0");
      }
    }

    for (const cl of c.classes) {
      if (cl.estateMin > cl.estateMax || cl.estateMin < 0)
        fail(`${c.id}.${cl.id} : patrimoine`);
      if (cl.income <= 0) fail(`${c.id}.${cl.id} : salaire`);
    }

    for (const list of Object.values(c.names)) {
      for (const name of list) {
        if (name.includes(" ")) fail(`'${name}' contient un espace`);
        if (!/^\p{Lu}/u.test(name)) fail(`'${name}' sans majuscule`);
        if (seenNames.has(name)) fail(`doublon '${name}'`);
        seenNames.add(name);
      }
    }
  }
}

const world = toWorld(raw as unknown as RawWorld);
validateWorld(world); // échoue au démarrage si les données sont mauvaises

export const getWorld = (): World => world;

export const getCulture = (id: string): CultureData => {
  const c = world.cultures.find((x) => x.id === id);
  if (!c) throw new Error(`culture '${id}' absente de world.json`);
  return c;
};
