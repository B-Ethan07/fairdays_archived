import raw from "../data/careers.json";
import type { Rng } from "../core/rng";
import { randInt } from "../core/rng";
import type { Stat, Stats } from "../core/stats";

export const WORK_MIN_AGE = 16;
export const APPRENTICE_RANK = 0;
export const ENTRY_RANK = 1;

const PERFORMANCE_SPREAD = 10;
const WORK_HARD_BONUS = 15;
const PERFORMANCE_GOOD = 70;
const PERFORMANCE_OK = 40;
const PERFORMANCE_BAD = 25;
const BAD_YEARS_BEFORE_DISMISSAL = 2;
const DEFAULT_PROMOTION_XP = 5;

/** 0 aucun, 1 secondaire (ou apprentissage), 2 université. */
export type Level = 0 | 1 | 2;
export type Apprenticeship = "never" | "ongoing" | "graduated";

export interface RankData {
  id: string;
  income: number;
  promotionXp: number;
  minLevel: Level;
}

export interface CareerData {
  id: string;
  stat: Stat;
  dismissal: boolean;
  filieres: string[];
  familyOnly: boolean;
  ranks: RankData[];
}

export interface CareerState {
  career: string | null;
  rank: number;
  experience: number;
  performance: number;
  badYears: number;
  apprenticeship: Apprenticeship;
}

export type CareerEvent =
  | { kind: "apprentice_income"; amount: number }
  | { kind: "income"; amount: number }
  | { kind: "promoted"; career: string; rank: string }
  | { kind: "promotion_blocked"; career: string; rank: string }
  | { kind: "fired"; career: string };

// --- Données (snake_case dans le JSON, camelCase ici) -----------------------

interface RawRank {
  id: string;
  income: number;
  promotion_xp?: number;
  min_level?: number;
}
interface RawCareer {
  id: string;
  stat: Stat;
  dismissal?: boolean;
  filieres?: string[];
  family_only?: boolean;
  ranks: RawRank[];
}
interface RawCareers {
  careers: RawCareer[];
  family_trades: Record<string, { career: string }>;
}

const rawData = raw as unknown as RawCareers;

const CAREERS: CareerData[] = rawData.careers.map((c) => ({
  id: c.id,
  stat: c.stat,
  dismissal: c.dismissal ?? true,
  filieres: c.filieres ?? [],
  familyOnly: c.family_only ?? false,
  ranks: c.ranks.map((r) => ({
    id: r.id,
    income: r.income,
    promotionXp: r.promotion_xp ?? DEFAULT_PROMOTION_XP,
    minLevel: (r.min_level ?? 0) as Level,
  })),
}));

const FAMILY_TRADES: Record<string, string> = Object.fromEntries(
  Object.entries(rawData.family_trades).map(([cls, t]) => [cls, t.career]),
);

export const careerData = (id: string): CareerData | undefined =>
  CAREERS.find((c) => c.id === id);

export const allCareers = (): readonly CareerData[] => CAREERS;

/** Métier de la famille d'une classe sociale. */
export function familyTrade(classId: string): string {
  const id = FAMILY_TRADES[classId];
  if (!id) throw new Error(`classe '${classId}' sans métier familial`);
  return id;
}

/**
 * Peut entrer dans ce métier au rang d'entrée ?
 * - le métier de la famille : toujours (piston) ;
 * - un métier réservé à la famille : jamais autrement ;
 * - sinon : le niveau de diplôme exigé par le rang d'entrée.
 */
export function canEnter(
  careerId: string,
  classId: string,
  level: Level,
): boolean {
  const data = careerData(careerId);
  if (!data) return false;
  if (familyTrade(classId) === careerId) return true;
  const entry = data.ranks[ENTRY_RANK];
  return !data.familyOnly && entry !== undefined && level >= entry.minLevel;
}

// --- État -------------------------------------------------------------------

export const emptyCareer = (): CareerState => ({
  career: null,
  rank: 0,
  experience: 0,
  performance: 0,
  badYears: 0,
  apprenticeship: "never",
});

const clamp = (v: number, lo: number, hi: number) =>
  Math.min(hi, Math.max(lo, v));

function currentCareer(s: CareerState): CareerData | undefined {
  return s.career ? careerData(s.career) : undefined;
}

function currentRank(s: CareerState): RankData | undefined {
  return currentCareer(s)?.ranks[s.rank];
}

export const isEmployed = (s: CareerState): boolean =>
  currentRank(s) !== undefined;
export const isApprentice = (s: CareerState): boolean =>
  s.apprenticeship === "ongoing";
export const rankId = (s: CareerState): string | null =>
  currentRank(s)?.id ?? null;
export const currentIncome = (s: CareerState): number =>
  currentRank(s)?.income ?? 0;

function setJob(s: CareerState, careerId: string, rank: number): void {
  const last = (careerData(careerId)?.ranks.length ?? 1) - 1;
  s.career = careerId;
  s.rank = Math.min(rank, last);
  s.experience = 0;
  s.performance = 0;
  s.badYears = 0;
}

/** Prend un nouvel emploi. Abandonne un apprentissage en cours. */
export function startCareer(
  s: CareerState,
  careerId: string,
  rank: number,
  classId: string,
): boolean {
  const data = careerData(careerId);
  if (!data) return false;
  if (data.familyOnly && familyTrade(classId) !== careerId) return false;
  setJob(s, careerId, rank);
  if (isApprentice(s)) s.apprenticeship = "never";
  return true;
}

export function beginApprenticeship(s: CareerState, careerId: string): boolean {
  if (!careerData(careerId)) return false;
  setJob(s, careerId, APPRENTICE_RANK);
  s.apprenticeship = "ongoing";
  return true;
}

/** Fin d'apprentissage : on garde le métier, au rang d'entrée. */
export function graduate(s: CareerState): void {
  if (!s.career || !isApprentice(s)) return;
  setJob(s, s.career, ENTRY_RANK);
  s.apprenticeship = "graduated";
}

/** Démission : plus de métier, mais l'apprentissage terminé reste acquis. */
export function quit(s: CareerState): void {
  const apprenticeship = isApprentice(s) ? "never" : s.apprenticeship;
  Object.assign(s, emptyCareer(), { apprenticeship });
}

/** Métier de la famille au rang d'entrée (pour la création et les tests). */
export function familyEntry(classId: string): CareerState {
  const s = emptyCareer();
  setJob(s, familyTrade(classId), ENTRY_RANK);
  return s;
}

// --- Année de travail -------------------------------------------------------

/** Une année : tirage de la performance, puis `workYear`. `level` = diplôme pour ce métier. */
export function yearly(
  rng: Rng,
  s: CareerState,
  stats: Stats,
  age: number,
  workHard: boolean,
  level: Level,
): CareerEvent[] {
  if (isApprentice(s))
    return [{ kind: "apprentice_income", amount: currentIncome(s) }];
  if (age < WORK_MIN_AGE) return [];
  const data = currentCareer(s);
  if (!data) return [];
  const spread = randInt(rng, -PERFORMANCE_SPREAD, PERFORMANCE_SPREAD);
  const effort = workHard ? WORK_HARD_BONUS : 0;
  const performance = clamp(stats[data.stat] + spread + effort, 0, 100);
  return workYear(s, performance, workHard, level);
}

/** Expérience, promotion, licenciement et salaire pour une performance donnée. */
export function workYear(
  s: CareerState,
  performance: number,
  workHard: boolean,
  level: Level,
): CareerEvent[] {
  const data = currentCareer(s);
  const current = data?.ranks[s.rank];
  if (!s.career || !data || !current) return [];
  const careerId = s.career;
  s.performance = performance;

  s.badYears = performance < PERFORMANCE_BAD ? s.badYears + 1 : 0;
  if (data.dismissal && s.badYears >= BAD_YEARS_BEFORE_DISMISSAL) {
    const apprenticeship = s.apprenticeship;
    Object.assign(s, emptyCareer(), { apprenticeship });
    return [{ kind: "fired", career: careerId }];
  }

  const before = s.experience;
  s.experience +=
    performance >= PERFORMANCE_GOOD ? 2 : performance >= PERFORMANCE_OK ? 1 : 0;

  const events: CareerEvent[] = [];
  if (s.rank < data.ranks.length - 1 && s.experience >= current.promotionXp) {
    const next = data.ranks[s.rank + 1];
    if (level >= next.minLevel) {
      s.experience -= current.promotionXp;
      s.rank += 1;
      events.push({ kind: "promoted", career: careerId, rank: next.id });
    } else {
      // Promotion bloquée : l'expérience reste au seuil, l'alerte n'est donnée qu'une fois.
      s.experience = current.promotionXp;
      if (before < current.promotionXp) {
        events.push({
          kind: "promotion_blocked",
          career: careerId,
          rank: next.id,
        });
      }
    }
  }

  const base = data.ranks[s.rank].income;
  const amount = workHard ? Math.floor((base * 3) / 2) : base;
  events.push({ kind: "income", amount });
  return events;
}
