import raw from "../data/education.json";
import type { Rng } from "../core/rng";
import { randInt } from "../core/rng";
import { addStat, type Stat, type Stats } from "../core/stats";
import type { CultureId } from "../world/names";
import { careerData, type CareerData, type Level } from "./career";

export const PRIMARY_MIN_AGE = 5;
export const SECONDARY_MIN_AGE = 10;
export const UNIVERSITY_MIN_AGE = 18;
export const LEVEL_SECONDARY: Level = 1;
export const LEVEL_UNIVERSITY: Level = 2;

const PRIMARY_GAIN = 1;
const SCHOOL_SPREAD = 10;
const SCHOOL_BAD = 15;
const SCHOOL_PASSIVE_GAIN = 1;
const STUDY_HARD_GAIN = 2;
const STUDY_HARD_BONUS = 15;
const BAD_YEARS_BEFORE_EXPULSION = 3;
const SCHOLARSHIP_MIN_PERFORMANCE = 70;

export type Stage = "none" | "primary" | "secondary" | "university";
export type Payer = "free" | "scholarship" | "family" | "player";

export interface Funding {
  payer: Payer;
  amount: number;
}

export interface Diploma {
  filiere: string;
  level: Level;
}

export interface EducationState {
  stage: Stage;
  filiere: string | null;
  yearsInStage: number;
  yearsTotal: number;
  performance: number;
  badYears: number;
  diplomas: Diploma[];
  /** Métiers dont l'apprentissage est terminé (vaut le niveau 1 pour ce métier). */
  certificates: string[];
}

export type EducationEvent =
  | { kind: "enrolled"; stage: Stage; culture: CultureId }
  | { kind: "school_gain"; stat: Stat; gain: number; value: number }
  | { kind: "expelled"; stage: Stage }
  | { kind: "diploma_earned"; filiere: string; level: Level };

// --- Données ----------------------------------------------------------------

interface RawEducation {
  filieres: { id: string; stat: Stat }[];
  cultures: Record<
    string,
    {
      primary: { stats: Stat[] };
      secondary: { filieres: string[] };
      university: {
        filieres: { id: string; years: number }[];
        cost?: number;
        free_classes?: string[];
        entry?: { stat: Stat; min: number };
      };
    }
  >;
}

const DATA = raw as unknown as RawEducation;
const FILIERE_STAT: Record<string, Stat> = Object.fromEntries(
  DATA.filieres.map((f) => [f.id, f.stat]),
);

export interface CultureEducation {
  primaryStats: Stat[];
  secondaryFilieres: string[];
  universityFilieres: { id: string; years: number }[];
  universityCost: number;
  freeClasses: string[];
  entry: { stat: Stat; min: number } | null;
}

export function educationOf(culture: CultureId): CultureEducation {
  const c = DATA.cultures[culture];
  if (!c) throw new Error(`culture '${culture}' absente de education.json`);
  return {
    primaryStats: c.primary.stats,
    secondaryFilieres: c.secondary.filieres,
    universityFilieres: c.university.filieres,
    universityCost: c.university.cost ?? 0,
    freeClasses: c.university.free_classes ?? [],
    entry: c.university.entry ?? null,
  };
}

export function filiereStat(id: string): Stat {
  const stat = FILIERE_STAT[id];
  if (!stat) throw new Error(`filière '${id}' inconnue`);
  return stat;
}

// --- État -------------------------------------------------------------------

export const emptyEducation = (): EducationState => ({
  stage: "none",
  filiere: null,
  yearsInStage: 0,
  yearsTotal: 0,
  performance: 0,
  badYears: 0,
  diplomas: [],
  certificates: [],
});

export const inSchool = (s: EducationState): boolean => s.stage !== "none";

function holdsLevel(
  s: EducationState,
  career: CareerData,
  level: Level,
): boolean {
  if (level === 0) return true;
  const compatible = (filiere: string) =>
    career.filieres.length === 0 || career.filieres.includes(filiere);
  return (
    s.diplomas.some((d) => d.level >= level && compatible(d.filiere)) ||
    (level <= LEVEL_SECONDARY && s.certificates.includes(career.id))
  );
}

/** Niveau de diplôme détenu pour ce métier. */
export function levelFor(s: EducationState, career: CareerData): Level {
  const levels: Level[] = [2, 1];
  return levels.find((l) => holdsLevel(s, career, l)) ?? 0;
}

export function levelOf(s: EducationState, careerId: string): Level {
  const career = careerData(careerId);
  return career ? levelFor(s, career) : 0;
}

export function addCertificate(s: EducationState, careerId: string): void {
  if (!s.certificates.includes(careerId)) s.certificates.push(careerId);
}

function addDiploma(s: EducationState, filiere: string, level: Level): void {
  const existing = s.diplomas.find((d) => d.filiere === filiere);
  if (existing) existing.level = Math.max(existing.level, level) as Level;
  else s.diplomas.push({ filiere, level });
}

function enroll(
  s: EducationState,
  stage: Stage,
  filiere: string | null,
  yearsTotal: number,
): void {
  s.stage = stage;
  s.filiere = filiere;
  s.yearsInStage = 0;
  s.yearsTotal = yearsTotal;
  s.badYears = 0;
}

/** Quitte l'école. Diplômes et dernière performance sont conservés. */
export function leave(s: EducationState): void {
  enroll(s, "none", null, 0);
}

export function trackOpen(
  s: EducationState,
  culture: CultureId,
  filiere: string,
): boolean {
  return (
    s.stage === "secondary" &&
    educationOf(culture).secondaryFilieres.includes(filiere)
  );
}

export function chooseTrack(
  s: EducationState,
  culture: CultureId,
  filiere: string,
): boolean {
  if (!trackOpen(s, culture, filiere)) return false;
  s.filiere = filiere;
  s.badYears = 0;
  return true;
}

/** Y aura-t-il une année d'études quand le personnage aura `nextAge` ans ? */
export function studiesInYear(s: EducationState, nextAge: number): boolean {
  switch (s.stage) {
    case "none":
      return false;
    case "primary":
      return nextAge >= SECONDARY_MIN_AGE;
    case "secondary":
      return nextAge < UNIVERSITY_MIN_AGE;
    case "university":
      return true;
  }
}

/** Condition d'entrée de la culture (stat). L'âge et le financement sont vérifiés ailleurs. */
export function canStartUniversity(
  s: EducationState,
  culture: CultureId,
  filiere: string,
  stats: Stats,
): boolean {
  if (inSchool(s)) return false;
  const data = educationOf(culture);
  if (!data.universityFilieres.some((t) => t.id === filiere)) return false;
  return data.entry === null || stats[data.entry.stat] >= data.entry.min;
}

export function startUniversity(
  s: EducationState,
  culture: CultureId,
  filiere: string,
): boolean {
  if (inSchool(s)) return false;
  const track = educationOf(culture).universityFilieres.find(
    (t) => t.id === filiere,
  );
  if (!track) return false;
  enroll(s, "university", filiere, track.years);
  return true;
}

/** Qui paie : gratuité, bourse, famille, puis joueur. Null si personne. */
export function universityFunding(
  s: EducationState,
  culture: CultureId,
  classId: string,
  filiere: string,
  estate: number,
  parentAlive: boolean,
  money: number,
): Funding | null {
  const data = educationOf(culture);
  const track = data.universityFilieres.find((t) => t.id === filiere);
  if (!track) return null;
  const total = data.universityCost * track.years;

  if (total === 0 || data.freeClasses.includes(classId))
    return { payer: "free", amount: 0 };
  if (s.performance >= SCHOLARSHIP_MIN_PERFORMANCE)
    return { payer: "scholarship", amount: 0 };
  if (parentAlive && estate >= total) return { payer: "family", amount: total };
  if (money >= total) return { payer: "player", amount: total };
  return null;
}

// --- Année scolaire ---------------------------------------------------------

/** Filière du secondaire où le stat est le plus haut (la première en cas d'égalité). */
function defaultFiliere(filieres: string[], stats: Stats): string {
  let best = filieres[0];
  for (const f of filieres) {
    if (stats[filiereStat(f)] > stats[filiereStat(best)]) best = f;
  }
  return best;
}

/**
 * Une année scolaire. Renvoie les nouveaux stats (immuables) et les événements.
 * `age` : âge atteint pendant l'année. `studyHard` : sans effet au primaire.
 */
export function yearly(
  rng: Rng,
  s: EducationState,
  stats: Stats,
  age: number,
  culture: CultureId,
  studyHard: boolean,
): { stats: Stats; events: EducationEvent[] } {
  const data = educationOf(culture);
  const events: EducationEvent[] = [];
  let current = stats;

  if (s.stage === "none" && age === PRIMARY_MIN_AGE) {
    enroll(s, "primary", null, 0);
    events.push({ kind: "enrolled", stage: "primary", culture });
  }
  if (s.stage === "primary" && age >= SECONDARY_MIN_AGE) {
    enroll(s, "secondary", defaultFiliere(data.secondaryFilieres, current), 0);
    events.push({ kind: "enrolled", stage: "secondary", culture });
  }
  if (s.stage === "secondary" && age >= UNIVERSITY_MIN_AGE) {
    if (s.filiere) {
      addDiploma(s, s.filiere, LEVEL_SECONDARY);
      events.push({
        kind: "diploma_earned",
        filiere: s.filiere,
        level: LEVEL_SECONDARY,
      });
    }
    leave(s);
    return { stats: current, events };
  }

  if (s.stage === "primary") {
    const r = primaryYear(s, current, data.primaryStats);
    current = r.stats;
    events.push(...r.events);
  } else if (s.stage === "secondary" || s.stage === "university") {
    const r = studyYear(rng, s, current, studyHard);
    current = r.stats;
    events.push(...r.events);
  }
  return { stats: current, events };
}

function primaryYear(
  s: EducationState,
  stats: Stats,
  primaryStats: Stat[],
): { stats: Stats; events: EducationEvent[] } {
  s.yearsInStage += 1;
  const events: EducationEvent[] = [];
  let current = stats;
  for (const stat of primaryStats) {
    const before = current[stat];
    current = addStat(current, stat, PRIMARY_GAIN);
    if (current[stat] > before) {
      events.push({
        kind: "school_gain",
        stat,
        gain: current[stat] - before,
        value: current[stat],
      });
    }
  }
  return { stats: current, events };
}

function studyYear(
  rng: Rng,
  s: EducationState,
  stats: Stats,
  studyHard: boolean,
): { stats: Stats; events: EducationEvent[] } {
  if (!s.filiere) return { stats, events: [] };
  const filiere = s.filiere;
  const stat = filiereStat(filiere);

  const spread = randInt(rng, -SCHOOL_SPREAD, SCHOOL_SPREAD);
  const effort = studyHard ? STUDY_HARD_BONUS : 0;
  const performance = clamp(stats[stat] + spread + effort, 0, 100);
  s.performance = performance;
  s.yearsInStage += 1;
  s.badYears = performance < SCHOOL_BAD ? s.badYears + 1 : 0;

  if (s.badYears >= BAD_YEARS_BEFORE_EXPULSION) {
    const stage = s.stage;
    leave(s);
    return { stats, events: [{ kind: "expelled", stage }] };
  }

  const events: EducationEvent[] = [];
  const gain = SCHOOL_PASSIVE_GAIN + (studyHard ? STUDY_HARD_GAIN : 0);
  const before = stats[stat];
  const after = addStat(stats, stat, gain);
  if (after[stat] > before) {
    events.push({
      kind: "school_gain",
      stat,
      gain: after[stat] - before,
      value: after[stat],
    });
  }

  if (s.stage === "university" && s.yearsInStage >= s.yearsTotal) {
    addDiploma(s, filiere, LEVEL_UNIVERSITY);
    events.push({ kind: "diploma_earned", filiere, level: LEVEL_UNIVERSITY });
    leave(s);
  }
  return { stats: after, events };
}

const clamp = (v: number, lo: number, hi: number) =>
  Math.min(hi, Math.max(lo, v));
