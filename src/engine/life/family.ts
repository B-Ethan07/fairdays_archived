import { randBool, randInt, type Rng } from "../core/rng";
import { adultStats, newbornStats, type Stats } from "../core/stats";
import { subcultureOf } from "../people/character";
import {
  ageOneYear,
  newPerson,
  type Person,
  type PersonId,
} from "../people/person";
import {
  BOND,
  parentsOf,
  relationOf,
  siblingsOf,
  spouseOf,
  type BirthRelation,
  type Tie,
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

export const MAX_FRIENDS = 5;
export const INTERACTIONS_PER_YEAR = 2;

const BIRTH_CHANCE = 0.2;
const MOTHER_MIN_AGE = 16;
const MOTHER_MAX_AGE = 40;
const SPOUSE_AGE_SPREAD: [number, number] = [-3, 5];
const FRIEND_AGE_SPREAD = 3;
const BOND_MAX = 100;
/** Proximité perdue par an sans voir la personne : rapide pour un ami, très lente pour la famille. */
const EROSION = { friend: 5, family: 1 };

/** Stats d'adulte d'une personne ; pour le joueur, ses stats actuelles. */
const statsOf = (game: Game, person: Person): Stats | undefined =>
  person.id === game.player.person.id ? game.player.stats : person.stats;

// --- Liens ---------------------------------------------------------------------

/** Lien du joueur avec cette personne : famille, ami, ou null. */
export function tieOf(game: Game, person: Person): Tie | null {
  return (
    relationOf(game.player.person, person) ??
    (game.friends.includes(person.id) ? "friend" : null)
  );
}

/** Change la proximité (bornée 0–100). Renvoie la variation réellement appliquée. */
export function shiftBond(game: Game, id: PersonId, amount: number): number {
  const before = game.bonds[id] ?? 0;
  const after = Math.min(BOND_MAX, Math.max(0, before + amount));
  game.bonds[id] = after;
  return after - before;
}

/** Un nouvel ami, d'âge proche de celui du joueur. */
export function befriend(game: Game, rng: Rng): Person {
  const { player } = game;
  const age = Math.max(
    0,
    player.person.age + randInt(rng, -FRIEND_AGE_SPREAD, FRIEND_AGE_SPREAD),
  );
  const friend = newPerson(
    rng,
    player.culture,
    randomGender(rng),
    age,
    randomAppearance(rng, profileOf(player.culture)),
  );
  game.people[friend.id] = friend;
  game.bonds[friend.id] = BOND.friend;
  game.friends.push(friend.id);
  return friend;
}

/** Fin d'une amitié : l'ami quitte le registre et libère sa place. */
export function removeFriend(game: Game, id: PersonId): void {
  game.friends = game.friends.filter((f) => f !== id);
  game.socialized = game.socialized.filter((f) => f !== id);
  delete game.people[id];
  delete game.bonds[id];
}

/** Fin de l'année sociale : érosion pour ceux qu'on n'a pas vus, puis budget d'interactions remis à neuf. */
export function socialYear(game: Game): LifeLog[] {
  const log: LifeLog[] = [];
  for (const id of Object.keys(game.bonds)) {
    const person = game.people[id];
    if (!person?.alive || game.socialized.includes(id)) continue;

    const isFriend = game.friends.includes(id);
    shiftBond(game, id, -(isFriend ? EROSION.friend : EROSION.family));
    if (isFriend && game.bonds[id] === 0) {
      removeFriend(game, id);
      log.push({ kind: "friendship_ended", name: person.name });
    }
  }
  game.socialized = [];
  game.interactionsLeft = INTERACTIONS_PER_YEAR;
  return log;
}

// --- Mariage et naissances ----------------------------------------------------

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

// --- Année -----------------------------------------------------------------------

/**
 * Vieillit tout l'entourage. Seuls les décès de proches suivis (famille, amis) sont racontés ;
 * un ami mort libère sa place.
 */
export function agePeople(game: Game, rng: Rng): LifeLog[] {
  const log: LifeLog[] = [];
  for (const person of Object.values(game.people)) {
    if (!ageOneYear(person, rng, 1)) continue;
    const relation = tieOf(game, person);
    if (!relation) continue;
    log.push({
      kind: "relative_died",
      relation,
      gender: person.gender,
      name: person.name,
      age: person.age,
    });
    if (relation === "friend") removeFriend(game, person.id);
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
