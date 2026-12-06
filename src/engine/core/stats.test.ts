import { describe, it, expect } from "vitest";
import { mulberry32 } from "./rng";
import {
  STAT_MAX,
  STAT_MIN,
  BASE_MIN,
  BASE_MAX,
  BIRTH_MIN,
  BIRTH_MAX,
  addStat,
  adultStats,
  deathFactor,
  newbornStats,
  uniformStats,
  statsFrom,
} from "./stats";

const NEUTRAL = { physical: 1, looks: 1, intellect: 1, charisma: 1, magic: 1 };

describe("stats", () => {
  it("borne les valeurs", () => {
    expect(addStat(uniformStats(95), "physical", 10).physical).toBe(STAT_MAX);
    expect(addStat(uniformStats(5), "looks", -200).looks).toBe(STAT_MIN);
    expect(statsFrom(() => 150).magic).toBe(STAT_MAX);
  });

  it("ne mute pas l'objet d'origine", () => {
    const s = uniformStats(50);
    addStat(s, "intellect", 5);
    expect(s.intellect).toBe(50);
  });

  it("module la mortalité par le physique", () => {
    expect(deathFactor(uniformStats(50))).toBeCloseTo(1.0);
    expect(deathFactor({ ...uniformStats(50), physical: 0 })).toBeCloseTo(1.5);
    expect(deathFactor({ ...uniformStats(50), physical: 100 })).toBeCloseTo(
      0.5,
    );
  });

  it("tirage adulte dans la plage de base sans bonus", () => {
    const rng = mulberry32(1);
    for (let i = 0; i < 200; i++) {
      const s = adultStats(rng, NEUTRAL, 1);
      for (const v of Object.values(s)) {
        expect(v).toBeGreaterThanOrEqual(BASE_MIN);
        expect(v).toBeLessThanOrEqual(BASE_MAX);
      }
    }
  });

  it("nouveau-né faible sans parents", () => {
    const rng = mulberry32(2);
    for (let i = 0; i < 200; i++) {
      const s = newbornStats(rng, NEUTRAL, 1);
      expect(s.physical).toBeGreaterThanOrEqual(BIRTH_MIN);
      expect(s.physical).toBeLessThanOrEqual(BIRTH_MAX);
    }
  });

  it("sans chance de magie ni parents magiques, pas de magie", () => {
    const rng = mulberry32(3);
    const parents = statsFrom((s) => (s === "magic" ? 0 : 50));
    for (let i = 0; i < 500; i++) {
      expect(
        newbornStats(rng, NEUTRAL, 0, { father: parents, mother: parents })
          .magic,
      ).toBe(0);
    }
  });

  it("des parents forts donnent un enfant plus fort", () => {
    const mean = (parents?: { father: any; mother: any }) => {
      const rng = mulberry32(4);
      let total = 0;
      for (let i = 0; i < 500; i++)
        total += newbornStats(rng, NEUTRAL, 1, parents).physical;
      return total / 500;
    };
    const strong = mean({
      father: uniformStats(100),
      mother: uniformStats(100),
    });
    const weak = mean({ father: uniformStats(0), mother: uniformStats(0) });
    expect(strong).toBeGreaterThan(weak + 10);
  });
});
