import { describe, it, expect } from "vitest";
import { mulberry32 } from "../core/rng";
import { uniformStats, type Stats } from "../core/stats";
import {
  emptyEducation,
  yearly,
  chooseTrack,
  startUniversity,
  canStartUniversity,
  universityFunding,
  levelFor,
  addCertificate,
  levelOf,
  studiesInYear,
  leave,
  type EducationState,
  type EducationEvent,
} from "./education";
import { careerData } from "./career";

/** Fait vivre l'école de `from` à `to` (inclus), renvoie les événements et les stats. */
function vivre(
  s: EducationState,
  stats: Stats,
  culture: "atheria" | "iron_khanate",
  from: number,
  to: number,
  studyHard = false,
) {
  const rng = mulberry32(11);
  const events: EducationEvent[] = [];
  let current = stats;
  for (let age = from; age <= to; age++) {
    const r = yearly(rng, s, current, age, culture, studyHard);
    current = r.stats;
    events.push(...r.events);
  }
  return { stats: current, events };
}

describe("education", () => {
  it("le cursus suit l'âge : primaire à 5 ans, secondaire à 10 ans", () => {
    const s = emptyEducation();
    vivre(s, uniformStats(60), "atheria", 1, 4);
    expect(s.stage).toBe("none");
    vivre(s, uniformStats(60), "atheria", 5, 5);
    expect(s.stage).toBe("primary");
    vivre(s, uniformStats(60), "atheria", 6, 10);
    expect(s.stage).toBe("secondary");
    expect(s.filiere).not.toBeNull();
  });

  it("le primaire fait progresser les stats de la culture", () => {
    const s = emptyEducation();
    const { stats } = vivre(s, uniformStats(10), "atheria", 5, 9);
    expect(stats.intellect).toBe(15);
    expect(stats.charisma).toBe(15);
    expect(stats.physical).toBe(10);
  });

  it("un bon élève obtient le diplôme du secondaire", () => {
    const s = emptyEducation();
    const { events } = vivre(s, uniformStats(60), "atheria", 5, 18);
    expect(s.stage).toBe("none");
    expect(s.diplomas).toEqual([{ filiere: "codex", level: 1 }]);
    expect(events).toContainEqual({
      kind: "diploma_earned",
      filiere: "codex",
      level: 1,
    });
  });

  it("trois mauvaises années de suite font renvoyer", () => {
    const s = emptyEducation();
    s.stage = "secondary";
    s.filiere = "codex";
    const { events } = vivre(s, uniformStats(0), "atheria", 10, 12);
    expect(events.at(-1)).toEqual({ kind: "expelled", stage: "secondary" });
    expect(s.stage).toBe("none");
  });

  it("l'université donne un diplôme de niveau 2 en fin de cursus", () => {
    const s = emptyEducation();
    expect(startUniversity(s, "atheria", "flow")).toBe(true);
    expect(s.yearsTotal).toBe(3);
    const { events } = vivre(s, uniformStats(80), "atheria", 20, 22);
    expect(events).toContainEqual({
      kind: "diploma_earned",
      filiere: "flow",
      level: 2,
    });
    expect(s.stage).toBe("none");
    expect(levelOf(s, "merchant")).toBe(2);
  });

  it("l'université refuse une filière absente ou une double inscription", () => {
    const s = emptyEducation();
    expect(startUniversity(s, "iron_khanate", "codex")).toBe(false);
    expect(startUniversity(s, "atheria", "root")).toBe(false);
    expect(startUniversity(s, "atheria", "codex")).toBe(true);
    expect(startUniversity(s, "atheria", "flow")).toBe(false);
  });

  it("la condition d'entrée dépend d'un stat selon la culture", () => {
    const s = emptyEducation();
    const stats = uniformStats(49);
    expect(canStartUniversity(s, "iron_khanate", "anvil", stats)).toBe(false);
    expect(
      canStartUniversity(s, "iron_khanate", "anvil", {
        ...stats,
        physical: 50,
      }),
    ).toBe(true);
    expect(canStartUniversity(s, "atheria", "codex", uniformStats(0))).toBe(
      true,
    );
  });

  it("un diplôme ouvre les métiers de sa filière", () => {
    const s = emptyEducation();
    s.diplomas.push({ filiere: "codex", level: 1 });
    expect(levelFor(s, careerData("official")!)).toBe(1);
    expect(levelFor(s, careerData("soldier")!)).toBe(0); // filière anvil
    expect(levelFor(s, careerData("laborer")!)).toBe(1); // toutes filières
  });

  it("un certificat d'apprentissage vaut le niveau 1 de son métier seulement", () => {
    const s = emptyEducation();
    addCertificate(s, "soldier");
    addCertificate(s, "soldier");
    expect(s.certificates).toHaveLength(1);
    expect(levelOf(s, "soldier")).toBe(1);
    expect(levelOf(s, "official")).toBe(0);
  });

  it("le financement suit l'ordre gratuit, bourse, famille, joueur", () => {
    const s = emptyEducation();
    const fund = (
      cls: string,
      estate: number,
      parent: boolean,
      money: number,
    ) => universityFunding(s, "atheria", cls, "codex", estate, parent, money);
    // Codex à Atheria : 4 ans à 6 deniers = 24
    expect(fund("priest", 0, false, 0)).toEqual({ payer: "free", amount: 0 });
    expect(fund("temple_servant", 10, true, 10)).toBeNull();
    expect(fund("temple_servant", 30, true, 0)).toEqual({
      payer: "family",
      amount: 24,
    });
    expect(fund("temple_servant", 30, false, 10)).toBeNull();
    expect(fund("temple_servant", 30, false, 24)).toEqual({
      payer: "player",
      amount: 24,
    });
    s.performance = 70;
    expect(fund("temple_servant", 0, false, 0)).toEqual({
      payer: "scholarship",
      amount: 0,
    });
  });

  it("le choix de filière exige le secondaire et une filière proposée", () => {
    const s = emptyEducation();
    expect(chooseTrack(s, "atheria", "codex")).toBe(false);
    s.stage = "secondary";
    s.filiere = "codex";
    expect(chooseTrack(s, "atheria", "root")).toBe(false);
    expect(chooseTrack(s, "atheria", "anvil")).toBe(true);
    expect(s.filiere).toBe("anvil");
  });

  it("les études ont lieu selon l'étape et l'âge suivant", () => {
    const s = emptyEducation();
    expect(studiesInYear(s, 10)).toBe(false);
    s.stage = "primary";
    expect(studiesInYear(s, 9)).toBe(false);
    expect(studiesInYear(s, 10)).toBe(true);
    s.stage = "secondary";
    expect(studiesInYear(s, 17)).toBe(true);
    expect(studiesInYear(s, 18)).toBe(false);
    leave(s);
    expect(s.stage).toBe("none");
  });
});
