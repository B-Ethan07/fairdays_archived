import { describe, it, expect } from "vitest";
import { mulberry32 } from "../core/rng";
import type { CultureId } from "./names";
import { getCulture } from "../world/world";
import {
  profileOf,
  randomAppearance,
  inheritAppearance,
  type Appearance,
} from "./appearance";

const N = 1000;

function tirages(culture: CultureId): Appearance[] {
  const rng = mulberry32(7);
  const profile = profileOf(culture);
  return Array.from({ length: N }, () => randomAppearance(rng, profile));
}

const part = (list: Appearance[], test: (a: Appearance) => boolean) =>
  list.filter(test).length / list.length;

describe("appearance", () => {
  it("les valeurs du profil existent dans les types", () => {
    const hair = ["black", "brown", "chestnut", "blond", "red"];
    const cultures: CultureId[] = [
      "atheria",
      "iron_khanate",
      "verridian_imperium",
      "azure_archipelago",
      "eldhor",
    ];
    for (const c of cultures) {
      for (const [h] of profileOf(c).hair) expect(hair).toContain(h);
    }
  });

  it("une valeur absente du profil n'est jamais tirée", () => {
    for (const a of tirages("azure_archipelago")) {
      expect(["blond", "red"]).not.toContain(a.hair);
      expect(["brown", "dark"]).not.toContain(a.skin);
    }
  });

  it("les cultures ont des traits distincts", () => {
    const azure = tirages("azure_archipelago");
    const khanate = tirages("iron_khanate");
    const verridian = tirages("verridian_imperium");
    const eldhor = tirages("eldhor");
    const dark = (a: Appearance) => a.skin === "brown" || a.skin === "dark";
    expect(part(azure, (a) => a.hair === "black")).toBeGreaterThan(0.7);
    expect(part(khanate, (a) => a.hair === "black")).toBeGreaterThan(0.5);
    expect(part(verridian, dark)).toBeGreaterThan(0.6);
    expect(part(khanate, dark)).toBeLessThan(0.05);
    const blue = (a: Appearance) => a.eyes === "blue";
    expect(part(eldhor, blue)).toBeGreaterThan(part(verridian, blue) + 0.1);
  });

  it("la variation héritée reste dans le profil de la culture", () => {
    const rng = mulberry32(9);
    const profile = profileOf("azure_archipelago");
    const parent = randomAppearance(rng, profile);
    for (let i = 0; i < N; i++) {
      const child = inheritAppearance(rng, parent, parent, profile);
      expect(profile.hair.some(([h, w]) => h === child.hair && w > 0)).toBe(
        true,
      );
      expect(profile.eyes.some(([e, w]) => e === child.eyes && w > 0)).toBe(
        true,
      );
      expect(profile.skin.some(([s, w]) => s === child.skin && w > 0)).toBe(
        true,
      );
    }
  });
});
