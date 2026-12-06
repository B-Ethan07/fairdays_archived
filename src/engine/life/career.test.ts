import { describe, it, expect } from "vitest";
import { mulberry32 } from "../core/rng";
import {
  canEnter,
  familyEntry,
  rankId,
  currentIncome,
  beginApprenticeship,
  graduate,
  quit,
  workYear,
  yearly,
  isEmployed,
  isApprentice,
  type CareerState,
} from "./career";
import { uniformStats } from "../core/stats";

describe("career", () => {
  it("le piston donne le métier de la famille au rang d'entrée", () => {
    const s = familyEntry("temple_servant");
    expect(s.career).toBe("laborer");
    expect(rankId(s)).toBe("hand");
    expect(currentIncome(s)).toBe(6);
  });

  it("l'entrée exige le diplôme, sauf pour le métier de la famille", () => {
    expect(canEnter("laborer", "temple_servant", 0)).toBe(true);
    expect(canEnter("soldier", "temple_servant", 0)).toBe(false);
    expect(canEnter("soldier", "temple_servant", 1)).toBe(true);
    expect(canEnter("soldier", "warrior", 0)).toBe(true);
    expect(canEnter("noble", "temple_servant", 2)).toBe(false);
    expect(canEnter("noble", "senatorial", 0)).toBe(true);
  });

  it("le travail dur accélère les promotions", () => {
    const s = familyEntry("temple_servant");
    expect(workYear(s, 80, true, 0)).toEqual([{ kind: "income", amount: 9 }]);
    expect(workYear(s, 80, true, 0)).toEqual([
      { kind: "promoted", career: "laborer", rank: "skilled" },
      { kind: "income", amount: 15 },
    ]);
    expect(s.experience).toBe(0);
  });

  it("sans diplôme, la promotion est bloquée puis accordée", () => {
    const s = familyEntry("warrior");
    expect(rankId(s)).toBe("soldier");
    expect(workYear(s, 80, false, 0)).toEqual([{ kind: "income", amount: 12 }]);
    expect(workYear(s, 80, false, 0)).toEqual([
      { kind: "promotion_blocked", career: "soldier", rank: "sergeant" },
      { kind: "income", amount: 12 },
    ]);
    expect(workYear(s, 80, false, 0)).toEqual([{ kind: "income", amount: 12 }]);
    expect(s.experience).toBe(4);
    expect(workYear(s, 80, false, 1)).toEqual([
      { kind: "promoted", career: "soldier", rank: "sergeant" },
      { kind: "income", amount: 18 },
    ]);
    expect(s.experience).toBe(2);
  });

  it("deux mauvaises années de suite font licencier", () => {
    const s = familyEntry("temple_servant");
    expect(workYear(s, 10, false, 0)).toEqual([{ kind: "income", amount: 6 }]);
    expect(workYear(s, 10, false, 0)).toEqual([
      { kind: "fired", career: "laborer" },
    ]);
    expect(isEmployed(s)).toBe(false);
  });

  it("la noblesse n'est jamais licenciée", () => {
    const s = familyEntry("senatorial");
    expect(s.career).toBe("noble");
    for (let i = 0; i < 5; i++) workYear(s, 0, false, 0);
    expect(isEmployed(s)).toBe(true);
  });

  it("l'apprenti gagne un petit salaire, puis est diplômé", () => {
    const s: CareerState = familyEntry("temple_servant");
    beginApprenticeship(s, "laborer");
    expect(isApprentice(s)).toBe(true);
    expect(yearly(mulberry32(1), s, uniformStats(50), 14, false, 0)).toEqual([
      { kind: "apprentice_income", amount: 5 },
    ]);
    graduate(s);
    expect(s.apprenticeship).toBe("graduated");
    expect(rankId(s)).toBe("hand");
  });

  it("démissionner conserve le diplôme d'apprentissage", () => {
    const s = familyEntry("herder");
    beginApprenticeship(s, "provider");
    graduate(s);
    quit(s);
    expect(isEmployed(s)).toBe(false);
    expect(s.apprenticeship).toBe("graduated");
  });
});
