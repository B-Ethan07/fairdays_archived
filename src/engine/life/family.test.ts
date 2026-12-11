import { describe, it, expect } from "vitest";
import { mulberry32 } from "../core/rng";
import {
  BOND,
  childrenOf,
  parentsOf,
  relationOf,
  siblingsOf,
  spouseOf,
} from "../people/relations";
import { inherit, marry, rollBirths } from "./family";
import { createGame, type Game } from "./game";
import { continueAs, heirsOf } from "./heritage";

function adultGame(): Game {
  const game = createGame(mulberry32(21));
  game.player.person.age = 25;
  return game;
}

/** Joueur marié avec un enfant. */
function familyGame(): Game {
  const game = adultGame();
  marry(game, mulberry32(1));
  rollBirths(game, mulberry32(2), 1);
  return game;
}

describe("conjoint et enfants", () => {
  it("le mariage crée un conjoint lié dans les deux sens", () => {
    const game = adultGame();
    marry(game, mulberry32(1));
    const spouse = spouseOf(game.people, game.player.person)!;
    expect(spouse.spouseId).toBe(game.player.person.id);
    expect(relationOf(game.player.person, spouse)).toBe("spouse");
    expect(game.bonds[spouse.id]).toBe(BOND.spouse);
  });

  it("un enfant a le joueur et son conjoint pour parents", () => {
    const game = familyGame();
    const [child] = childrenOf(game.people, game.player.person.id);
    expect(child.parentIds).toEqual([
      game.player.person.id,
      game.player.person.spouseId,
    ]);
    expect(child.stats).toBeDefined();
    expect(game.bonds[child.id]).toBe(BOND.child);
  });
});

describe("héritage du patrimoine", () => {
  it("à la mort des deux parents, le patrimoine est partagé", () => {
    const game = adultGame();
    const { person } = game.player;
    for (const p of parentsOf(game.people, person)) p.alive = false;
    game.player.family.estate = 100;
    const living = siblingsOf(game.people, person).filter((s) => s.alive).length;

    expect(inherit(game)).toEqual([
      { kind: "inherited", total: 100, heirs: 1 + living, share: Math.trunc(100 / (1 + living)) },
    ]);
    expect(game.player.family.estate).toBe(0);
  });
});

describe("mode héritage", () => {
  it("l'enfant prend la place du joueur mort", () => {
    const game = familyGame();
    const oldId = game.player.person.id;
    game.player.person.alive = false;
    game.player.money = 40;
    const [heir] = heirsOf(game);

    const next = continueAs(game, heir.id);
    expect(next.player.person.id).toBe(heir.id);
    expect(next.people[heir.id]).toBeUndefined();
    expect(next.people[oldId].alive).toBe(false);
    expect(next.player.family.estate).toBe(40);
    expect(relationOf(next.player.person, next.people[oldId])).toBe("parent");
    expect(next.bonds[oldId]).toBe(BOND.parent);
  });

  it("refuse tant que le joueur est vivant", () => {
    const game = familyGame();
    const [heir] = heirsOf(game);
    expect(() => continueAs(game, heir.id)).toThrow();
  });
});