import { describe, it, expect } from "vitest";
import { mulberry32 } from "../core/rng";
import { bornCharacter, subcultureOf } from "./character";
import { classData } from "../world/social";

describe("bornCharacter", () => {
  it("produit un personnage valide", () => {
    const rng = mulberry32(42);
    for (let i = 0; i < 200; i++) {
      const c = bornCharacter(rng);
      expect(c.person.age).toBe(0);
      expect(c.health).toBe(100);
      expect(c.money).toBe(0);
      expect(subcultureOf(c).id).toBe(c.subculture);

      const cls = classData(c.culture, c.class);
      expect(c.family.estate).toBeGreaterThanOrEqual(cls.estateMin);
      expect(c.family.estate).toBeLessThanOrEqual(cls.estateMax);
    }
  });

  it("la fratrie est plus jeune que la mère de 16 ans au moins, triée du plus âgé", () => {
    const rng = mulberry32(43);
    for (let i = 0; i < 200; i++) {
      const { family } = bornCharacter(rng);
      const ages = family.siblings.map((s) => s.age);
      for (const age of ages)
        expect(age + 16).toBeLessThanOrEqual(family.mother.age);
      expect([...ages].sort((a, b) => b - a)).toEqual(ages);
    }
  });

  it("les parents ont des stats d'adulte", () => {
    const { family } = bornCharacter(mulberry32(44));
    expect(family.father.stats).toBeDefined();
    expect(family.mother.stats).toBeDefined();
  });
});
