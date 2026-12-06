import { describe, it, expect } from "vitest";
import { getWorld, getCulture, validateWorld } from "./world";
import { STATS } from "../core/stats";

describe("world.json", () => {
  it("est valide", () => {
    expect(() => validateWorld(getWorld())).not.toThrow();
  });

  it("a une entrée par stat, dans l'ordre de STATS", () => {
    expect(getWorld().stats.map((s) => s.id)).toEqual([...STATS]);
  });

  it("les profils d'apparence ont des poids positifs", () => {
    for (const c of getWorld().cultures) {
      for (const list of [
        c.appearance.hair,
        c.appearance.eyes,
        c.appearance.skin,
      ]) {
        expect(list.reduce((s, [, w]) => s + w, 0)).toBeGreaterThan(0);
      }
    }
  });

  it("le Khan est plus physique qu'Eldhor", () => {
    const khan = getCulture("iron_khanate").subcultures[0].initialBonus;
    const eldhor = getCulture("eldhor").subcultures[0].initialBonus;
    expect(khan.physical).toBeGreaterThan(eldhor.physical);
    expect(eldhor.magic).toBeGreaterThan(khan.magic);
  });
});
