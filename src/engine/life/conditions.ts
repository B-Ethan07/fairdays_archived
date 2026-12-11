import { parentsOf, siblingsOf, spouseOf } from "../people/relations";
import { canEnter, isEmployed } from "./career";
import {
  canStartUniversity as eduCanStartUniversity,
  educationOf,
  inSchool,
  levelOf,
  trackOpen,
  universityFunding,
  UNIVERSITY_MIN_AGE,
  type Funding,
} from "./education";
import type { Game } from "./game";
import type { Condition } from "./schema";
import { MAX_FRIENDS } from "./family";

/** Financement de l'université pour ce personnage (null si personne ne peut payer). */
export function universityFundingFor(
  game: Game,
  filiere: string,
): Funding | null {
  const p = game.player;
  const parentAlive = parentsOf(game.people, p.person).some((x) => x.alive);
  return universityFunding(
    p.education,
    p.culture,
    p.class,
    filiere,
    p.family.estate,
    parentAlive,
    p.money,
  );
}

/** Âge, condition d'entrée et financement réunis. */
export function canStartUniversity(game: Game, filiere: string): boolean {
  const p = game.player;
  return (
    p.person.age >= UNIVERSITY_MIN_AGE &&
    eduCanStartUniversity(p.education, p.culture, filiere, p.stats) &&
    universityFundingFor(game, filiere) !== null
  );
}

/** Vrai si la condition est remplie. Ne modifie jamais le jeu. */
export function holds(condition: Condition, game: Game): boolean {
  const p = game.player;
  const career = p.career.career;
  const c = condition;

  switch (c.kind) {
    case "money_min":
      return p.money >= c.value;
    case "health_below":
      return p.health < c.value;
    case "reputation_min":
      return p.reputation >= c.value;
    case "family_estate_min":
      return p.family.estate >= c.value;
    case "family_estate_below":
      return p.family.estate < c.value;
    case "stat_at_least":
      return p.stats[c.stat] >= c.value;
    case "stat_below":
      return p.stats[c.stat] < c.value;
    case "class_in":
      return c.ids.includes(p.class);
    case "culture_in":
      return c.ids.includes(p.culture);
    case "has_flag":
      return game.flags.includes(c.flag);
    case "not_flag":
      return !game.flags.includes(c.flag);
    case "has_sibling":
      return siblingsOf(game.people, p.person).some((s) => s.alive);
    case "married":
      return spouseOf(game.people, p.person)?.alive === true;
    case "not_married":
      return spouseOf(game.people, p.person)?.alive !== true;
    case "friends_below_max":
      return game.friends.length < MAX_FRIENDS;
    case "apprenticed":
      return p.career.apprenticeship !== "never";
    case "not_apprenticed":
      return p.career.apprenticeship === "never";
    case "graduated":
      return p.career.apprenticeship === "graduated";
    case "not_graduated":
      return p.career.apprenticeship !== "graduated";
    case "has_career":
      return isEmployed(p.career);
    case "no_career":
      return !isEmployed(p.career);
    case "career_in":
      return career !== null && c.ids.includes(career);
    case "career_not_in":
      return !(career !== null && c.ids.includes(career));
    case "in_stage":
      return p.education.stage === c.stage;
    case "not_in_school":
      return !inSchool(p.education);
    case "diploma":
      return p.education.diplomas.some(
        (d) => d.filiere === c.filiere && d.level >= c.level,
      );
    case "track_open":
      return trackOpen(p.education, p.culture, c.filiere);
    case "not_on_track":
      return p.education.filiere !== c.filiere;
    case "has_track_choice":
      return educationOf(p.culture).secondaryFilieres.length > 1;
    case "can_enter":
      return canEnter(c.career, p.class, levelOf(p.education, c.career));
    case "can_start_university":
      return canStartUniversity(game, c.filiere);
    case "can_study":
      return educationOf(p.culture).universityFilieres.some((t) =>
        canStartUniversity(game, t.id),
      );
  }
}
