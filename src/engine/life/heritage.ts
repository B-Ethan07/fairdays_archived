import { defaultStats } from "../core/stats";
import type { Character } from "../people/character";
import type { Person, PersonId } from "../people/person";
import { childrenOf, initialBonds } from "../people/relations";
import { emptyCareer } from "./career";
import { emptyEducation } from "./education";
import { INTERACTIONS_PER_YEAR } from "./family";
import type { Game } from "./game";

/** Enfants vivants du joueur : les héritiers possibles. */
export const heirsOf = (game: Game): Person[] =>
  childrenOf(game.people, game.player.person.id).filter((c) => c.alive);

/**
 * Continue la partie dans la peau d'un enfant. Le joueur mort rejoint le registre
 * (il devient le parent du nouveau joueur) et son argent devient le patrimoine familial.
 */
export function continueAs(game: Game, heirId: PersonId): Game {
  const { player, people } = game;
  if (player.person.alive) throw new Error("le joueur est encore en vie");
  const heir = heirsOf(game).find((c) => c.id === heirId);
  if (!heir) throw new Error(`héritier invalide : ${heirId}`);

  const { stats, ...person } = heir;
  const next: Record<PersonId, Person> = {
    ...people,
    [player.person.id]: { ...player.person, stats: player.stats },
  };
  delete next[heirId];
  for (const id of game.friends) delete next[id];

  const character: Character = {
    person,
    culture: player.culture,
    subculture: player.subculture,
    class: player.class,
    family: { estate: player.money },
    stats: stats ?? defaultStats(),
    health: 100,
    money: 0,
    reputation: 0,
    career: emptyCareer(),
    education: emptyEducation(),
  };

  return {
    player: character,
    people: next,
    bonds: initialBonds(person, next),
    friends: [],
    socialized: [],
    interactionsLeft: INTERACTIONS_PER_YEAR,
    pendingEvent: null,
    flags: [],
    eventHistory: {},
    eventChance: game.eventChance,
  };
}
