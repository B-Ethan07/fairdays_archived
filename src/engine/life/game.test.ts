import { describe, it, expect } from "vitest";
import { mulberry32 } from "../core/rng";
import { uniformStats } from "../core/stats";
import { spouseOf } from "../people/relations";
import {
  createGame,
  pendingChoices,
  resolveEventChoice,
  type Game,
} from "./game";
import { applyEffect } from "./effects";

function partieAvec(id: string, age: number): Game {
  const game = createGame(mulberry32(3));
  game.eventChance = 0;
  game.pendingEvent = id;
  game.player.person.age = age;
  game.player.stats = uniformStats(50);
  return game;
}

describe("événements", () => {
  it("accepter un mariage donne un conjoint au personnage", () => {
    const game = partieAvec("marriage", 20);
    expect(pendingChoices(game).map((c) => c.id)).toEqual([
      "accept",
      "decline",
    ]);
    resolveEventChoice(game, mulberry32(4), 0);
    expect(spouseOf(game.people, game.player.person)).toBeDefined();
    expect(game.pendingEvent).toBeNull();
  });

  it("un choix invalide ne consomme pas l'événement", () => {
    const game = partieAvec("illness", 10);
    game.player.money = 0; // « healer » n'est pas proposé
    expect(() => resolveEventChoice(game, mulberry32(5), 1)).toThrow();
    expect(game.pendingEvent).toBe("illness");
    expect(() => resolveEventChoice(game, mulberry32(5), 0)).not.toThrow();
  });

  it("accepter un apprentissage donne le statut et le gain d'intellect", () => {
    const game = partieAvec("apprenticeship_offer", 14);
    resolveEventChoice(game, mulberry32(6), 0);
    expect(game.player.career.apprenticeship).toBe("ongoing");
    expect(game.player.stats.intellect).toBe(55);
  });
});

describe("effets", () => {
  it("l'argent ne devient jamais négatif", () => {
    const game = createGame(mulberry32(7));
    game.player.money = 3;
    expect(
      applyEffect(game, { kind: "money", amount: -8 }, mulberry32(1)),
    ).toEqual({ kind: "money", amount: -3 });
    expect(game.player.money).toBe(0);
  });

  it("la santé reste entre 0 et 100", () => {
    const game = createGame(mulberry32(8));
    const rng = mulberry32(1);
    game.player.health = 98;
    expect(applyEffect(game, { kind: "health", amount: 5 }, rng)).toEqual({
      kind: "health",
      amount: 2,
    });
    expect(game.player.health).toBe(100);
    applyEffect(game, { kind: "health", amount: -500 }, rng);
    expect(game.player.health).toBe(0);
  });
});
