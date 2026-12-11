import { describe, it, expect } from "vitest";
import { mulberry32 } from "../core/rng";
import { bornLife, subcultureOf } from "./character";
import { BOND, familyOf } from "./relations";
import { classData } from "../world/social";

describe("bornLife", () => {
  it("produit un personnage valide", () => {
    const rng = mulberry32(42);
    for (let i = 0; i < 200; i++) {
      const { player: c } = bornLife(rng);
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
      const { player, people } = bornLife(rng);
      const { parents, siblings } = familyOf(people, player.person);
      const mother = parents.find((p) => p.gender === "female")!;
      const ages = siblings.map((s) => s.age);
      for (const age of ages) expect(age + 16).toBeLessThanOrEqual(mother.age);
      expect([...ages].sort((a, b) => b - a)).toEqual(ages);
    }
  });

  it("les parents ont des stats d'adulte et une proximité de départ", () => {
    const { player, people, bonds } = bornLife(mulberry32(44));
    const { parents } = familyOf(people, player.person);
    expect(parents).toHaveLength(2);
    for (const p of parents) {
      expect(p.stats).toBeDefined();
      expect(bonds[p.id]).toBe(BOND.parent);
    }
  });
});
