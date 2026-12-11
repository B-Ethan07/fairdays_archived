import { randBool, randInt, type Rng } from "../core/rng";
import { adultStats, newbornStats, type Stats } from "../core/stats";
import { subcultureOf } from "../people/character";
import { ageOneYear, newPerson, type Person } from "../people/person";
import {
  BOND,
  parentsOf,
  relationOf,
  siblingsOf,
  spouseOf,
  type BirthRelation,
} from "../people/relations";
import {
  inheritAppearance,
  profileOf,
  randomAppearance,
} from "../world/appearance";
import { randomGender } from "../world/names";
import { WORK_MIN_AGE } from "./career";
import type { Game } from "./game";
import type { LifeLog } from "./log";

const BIRTH_CHANCE = 0.2;
const MOTHER_MIN_AGE = 16;
const MOTHER_MAX_AGE = 40;
const SPOUSE_AGE_SPREAD: [number, number] = [-3, 5];

/** Stats d'adulte d'une personne ; pour le joueur, ses stats actuelles. */
const statsOf = (game: Game, person: Person): Stats | undefined =>
  person.id === game.player.person.id ? game.player.stats : person.stats;

/** Mariage : crée le conjoint et le relie au joueur dans les deux sens. */
export function marry(game: Game, rng: Rng): void {
  const { player } = game;
  const sub = subcultureOf(player);
  const [minShift, maxShift] = SPOUSE_AGE_SPREAD;
  const spouse: Person = {
    ...newPerson(
      rng,
      player.culture,
      player.person.gender === "male" ? "female" : "male",
      Math.max(
        WORK_MIN_AGE,
        player.person.age + randInt(rng, minShift, maxShift),
      ),
      randomAppearance(rng, profileOf(player.culture)),
    ),
    stats: adultStats(rng, sub.initialBonus, sub.innateMagicChance),
    spouseId: player.person.id,
  };
  player.person.spouseId = spouse.id;
  game.people[spouse.id] = spouse;
  game.bonds[spouse.id] = BOND.spouse;
}

/** Un couple peut avoir un enfant si ses deux membres sont vivants et que la mère est en âge. */
const canBear = (couple: Person[]): boolean =>
  couple.length === 2 &&
  couple.every((p) => p.alive) &&
  couple.some(
    (p) =>
      p.gender === "female" &&
      p.age >= MOTHER_MIN_AGE &&
      p.age <= MOTHER_MAX_AGE,
  );

function bear(
  game: Game,
  rng: Rng,
  couple: Person[],
  relation: BirthRelation,
): LifeLog {
  const { player } = game;
  const [a, b] = couple;
  const look = inheritAppearance(
    rng,
    a.appearance,
    b.appearance,
    profileOf(player.culture),
  );
  const baby = newPerson(rng, player.culture, randomGender(rng), 0, look, [
    a.id,
    b.id,
  ]);

  // Seuls les enfants du joueur portent des stats (hérédité) ; frères et sœurs, non.
  const statsA = statsOf(game, a);
  const statsB = statsOf(game, b);
  if (relation === "child" && statsA && statsB) {
    const sub = subcultureOf(player);
    baby.stats = newbornStats(rng, sub.initialBonus, sub.innateMagicChance, {
      father: statsA,
      mother: statsB,
    });
  }
  game.people[baby.id] = baby;
  game.bonds[baby.id] = BOND[relation];
  return {
    kind: "relative_born",
    relation,
    gender: baby.gender,
    name: baby.name,
  };
}

/** Naissances de l'année : un frère ou une sœur, un enfant du joueur. */
export function rollBirths(
  game: Game,
  rng: Rng,
  chance = BIRTH_CHANCE,
): LifeLog[] {
  const { player, people } = game;
  const spouse = spouseOf(people, player.person);
  const couples: [Person[], BirthRelation][] = [
    [parentsOf(people, player.person), "sibling"],
    [
      spouse && player.person.age >= WORK_MIN_AGE
        ? [player.person, spouse]
        : [],
      "child",
    ],
  ];
  return couples.flatMap(([couple, relation]) =>
    canBear(couple) && randBool(rng, chance)
      ? [bear(game, rng, couple, relation)]
      : [],
  );
}

/** Vieillit tout l'entourage. Seuls les décès de proches suivis (parent, fratrie, conjoint, enfant) sont racontés. */
export function agePeople(game: Game, rng: Rng): LifeLog[] {
  const log: LifeLog[] = [];
  for (const person of Object.values(game.people)) {
    if (!ageOneYear(person, rng, 1)) continue;
    const relation = relationOf(game.player.person, person);
    if (relation) {
      log.push({
        kind: "relative_died",
        relation,
        gender: person.gender,
        name: person.name,
        age: person.age,
      });
    }
  }
  return [...log, ...rollBirths(game, rng)];
}

/** Héritage quand les deux parents sont morts. */
export function inherit(game: Game): LifeLog[] {
  const { player, people } = game;
  const parents = parentsOf(people, player.person);
  if (parents.length === 0 || parents.some((p) => p.alive)) return [];
  if (player.family.estate <= 0) return [];

  const heirs =
    1 + siblingsOf(people, player.person).filter((s) => s.alive).length;
  const total = player.family.estate;
  const share = Math.trunc(total / heirs);
  player.family.estate = 0;
  player.money += share;
  return [{ kind: "inherited", total, heirs, share }];
}
