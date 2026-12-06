import { describe, it, expect } from "vitest";
import { mulberry32 } from "../core/rng";
import { deathChance, ageOneYear, type Person } from "./person";

const look = { hair: "black", eyes: "brown", skin: "olive" } as const;

const newOld = (age: number): Person => ({
  name: "Test",
  gender: "male",
  age,
  alive: true,
  appearance: { ...look },
});

describe("person", () => {
  it("risque de mort selon l'âge", () => {
    expect(deathChance(3)).toBe(0.06);
    expect(deathChance(10)).toBe(0.012);
    expect(deathChance(70)).toBe(0.12);
    expect(deathChance(90)).toBe(0.25);
  });

  it("une personne morte ne vieillit plus", () => {
    const p = { ...newOld(40), alive: false };
    expect(ageOneYear(p, mulberry32(1), 1)).toBe(false);
    expect(p.age).toBe(40);
  });

  it("sans risque de mort, la personne ne meurt jamais", () => {
    const p = newOld(70);
    const rng = mulberry32(2);
    for (let i = 0; i < 100; i++) ageOneYear(p, rng, 0);
    expect(p.alive).toBe(true);
    expect(p.age).toBe(170);
  });
});
