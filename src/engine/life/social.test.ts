import { describe, it, expect } from "vitest";
import { mulberry32 } from "../core/rng";
import { parentsOf } from "../people/relations";
import { holds } from "./conditions";
import {
  befriend,
  INTERACTIONS_PER_YEAR,
  MAX_FRIENDS,
  socialYear,
} from "./family";
import { createGame } from "./game";
import { availableInteractions, interact } from "./interactions";

function gameWithFriend() {
  const game = createGame(mulberry32(21));
  game.player.person.age = 25;
  const friend = befriend(game, mulberry32(1));
  return { game, friend };
}

describe("interactions", () => {
  it("coûtent une unité de budget et font monter la proximité", () => {
    const { game, friend } = gameWithFriend();
    const before = game.bonds[friend.id];
    const log = interact(game, mulberry32(2), friend.id, "spend_time");
    expect(log?.targetName).toBe(friend.name);
    expect(game.bonds[friend.id]).toBeGreaterThan(before);
    expect(game.interactionsLeft).toBe(INTERACTIONS_PER_YEAR - 1);
    expect(game.socialized).toContain(friend.id);
  });

  it("sont impossibles sans budget", () => {
    const { game, friend } = gameWithFriend();
    game.interactionsLeft = 0;
    expect(availableInteractions(game, friend.id)).toEqual([]);
    expect(interact(game, mulberry32(2), friend.id, "spend_time")).toBeNull();
  });

  it("respectent les bornes de proximité", () => {
    const { game, friend } = gameWithFriend();
    const ids = () =>
      availableInteractions(game, friend.id).map((i) => i.def.id);
    game.bonds[friend.id] = 20;
    expect(ids()).toContain("make_up");
    expect(ids()).not.toContain("ask_help");
    game.bonds[friend.id] = 80;
    expect(ids()).not.toContain("make_up");
    expect(ids()).toContain("ask_help");
  });

  it("rompre une amitié libère la place", () => {
    const { game, friend } = gameWithFriend();
    interact(game, mulberry32(3), friend.id, "end_friendship");
    expect(game.friends).toEqual([]);
    expect(game.people[friend.id]).toBeUndefined();
  });
});

describe("amis et érosion", () => {
  it("le nombre d'amis est plafonné", () => {
    const game = createGame(mulberry32(22));
    const rng = mulberry32(5);
    for (let i = 0; i < MAX_FRIENDS; i++) befriend(game, rng);
    expect(holds({ kind: "friends_below_max" }, game)).toBe(false);
  });

  it("l'érosion frappe les amis vite, la famille lentement, et épargne ceux vus cette année", () => {
    const { game, friend } = gameWithFriend();
    const [parent] = parentsOf(game.people, game.player.person);
    const friendBefore = game.bonds[friend.id];
    const parentBefore = game.bonds[parent.id];

    socialYear(game);
    expect(game.bonds[friend.id]).toBe(friendBefore - 5);
    expect(game.bonds[parent.id]).toBe(parentBefore - 1);

    game.socialized.push(friend.id);
    socialYear(game);
    expect(game.bonds[friend.id]).toBe(friendBefore - 5);
    expect(game.interactionsLeft).toBe(INTERACTIONS_PER_YEAR);
  });

  it("une amitié éteinte libère la place", () => {
    const { game, friend } = gameWithFriend();
    game.bonds[friend.id] = 3;
    expect(socialYear(game)).toEqual([
      { kind: "friendship_ended", name: friend.name },
    ]);
    expect(game.friends).toEqual([]);
  });
});
