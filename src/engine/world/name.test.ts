import { describe, it, expect } from "vitest";
import { mulberry32 } from "../core/rng";
import { CULTURES, randomFirstName, randomFamilyName } from "./names";
import { getWorld, getCulture } from "./world";

describe("names", () => {
  it("CULTURES correspond exactement aux cultures de world.json", () => {
    expect(CULTURES.map((c) => getCulture(c).id)).toEqual(CULTURES);
    expect(getWorld().cultures.length).toBe(CULTURES.length);
  });

  it("chaque culture donne des noms non vides", () => {
    const rng = mulberry32(5);
    for (const c of CULTURES) {
      expect(randomFirstName(rng, c, "male")).not.toBe("");
      expect(randomFirstName(rng, c, "female")).not.toBe("");
      expect(randomFamilyName(rng, c)).not.toBe("");
    }
  });
});
