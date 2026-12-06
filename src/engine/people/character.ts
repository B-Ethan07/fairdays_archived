import type { Rng } from "../core/rng";
import { randInt, weightedPick } from "../core/rng";
import { randomCulture, randomGender, type CultureId } from "../world/names";
import { getCulture, type Subculture } from "../world/world";
import { adultStats, newbornStats, type Stats } from "../core/stats";
import {
  inheritAppearance,
  randomAppearance,
  profileOf,
} from "../world/appearance";
import { newPerson, type Person } from "./person";
import { classData } from "../world/social";
import { emptyCareer, type CareerState } from "../life/career";
import { emptyEducation, type EducationState } from "../life/education";

export interface Family {
  father: Person;
  mother: Person;
  siblings: Person[];
  /** Patrimoine transmis à la mort des parents. */
  estate: number;
}

export interface Character {
  person: Person;
  culture: CultureId;
  /** Id de la sous-culture (dans world.json). */
  subculture: string;
  /** Id de la classe sociale de la famille. Ne change pas. */
  class: string;
  family: Family;
  stats: Stats;
  health: number;
  money: number;
  reputation: number;
  married: boolean;
  career: CareerState;
  education: EducationState;
}

export function subcultureOf(character: Character): Subculture {
  const sub = getCulture(character.culture).subcultures.find(
    (s) => s.id === character.subculture,
  );
  if (!sub) throw new Error(`sous-culture '${character.subculture}' inconnue`);
  return sub;
}

/** Crée un nouveau personnage : parents, fratrie aînée, stats et patrimoine. */
export function bornCharacter(rng: Rng): Character {
  const culture = randomCulture(rng);
  const data = getCulture(culture);
  const subculture = weightedPick(rng, data.subcultures, (s) => s.weight);
  const cls = weightedPick(rng, data.classes, (c) => c.weight);
  const gender = randomGender(rng);
  const profile = profileOf(culture);
  const bonus = subculture.initialBonus;
  const magic = subculture.innateMagicChance;

  // Parents adultes. La mère a entre 17 et 35 ans, le père jusqu'à 10 ans de plus.
  const motherAge = randInt(rng, 17, 35);
  const fatherAge = motherAge + randInt(rng, 0, 10);
  const fatherStats = adultStats(rng, bonus, magic);
  const motherStats = adultStats(rng, bonus, magic);
  const father: Person = {
    ...newPerson(
      rng,
      culture,
      "male",
      fatherAge,
      randomAppearance(rng, profile),
    ),
    stats: fatherStats,
  };
  const mother: Person = {
    ...newPerson(
      rng,
      culture,
      "female",
      motherAge,
      randomAppearance(rng, profile),
    ),
    stats: motherStats,
  };

  // Fratrie aînée : chaque enfant naît 1 à 3 ans après le précédent,
  // et la mère doit avoir au moins 16 ans à sa naissance.
  const siblings: Person[] = [];
  let yearsBeforeBirth = 0;
  const count = randInt(rng, 0, 4);
  for (let i = 0; i < count; i++) {
    yearsBeforeBirth += randInt(rng, 1, 3);
    if (yearsBeforeBirth + 16 > motherAge) break;
    const look = inheritAppearance(
      rng,
      father.appearance,
      mother.appearance,
      profile,
    );
    siblings.push(
      newPerson(rng, culture, randomGender(rng), yearsBeforeBirth, look),
    );
  }
  siblings.sort((a, b) => b.age - a.age);

  // Le personnage
  const look = inheritAppearance(
    rng,
    father.appearance,
    mother.appearance,
    profile,
  );
  const person = newPerson(rng, culture, gender, 0, look);
  const stats = newbornStats(rng, bonus, magic, {
    father: fatherStats,
    mother: motherStats,
  });

  return {
    person,
    culture,
    subculture: subculture.id,
    class: cls.id,
    family: {
      father,
      mother,
      siblings,
      estate: randInt(rng, cls.estateMin, cls.estateMax),
    },
    stats,
    health: 100,
    money: 0,
    reputation: 0,
    married: false,
    career: emptyCareer(),
    education: emptyEducation(),
  };
}
