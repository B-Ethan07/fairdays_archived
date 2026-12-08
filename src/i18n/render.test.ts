import { describe, it, expect } from "vitest";
import { renderLog, type Translate } from "./render";

// Traduction factice : renvoie la clé et les arguments, pour vérifier le câblage.
const t: Translate = (key, named) =>
  named ? `${key}${JSON.stringify(named)}` : key;

describe("renderLog", () => {
  it("un résultat d'activité utilise la clé et les valeurs absolues", () => {
    const out = renderLog(
      {
        kind: "event_outcome",
        eventId: "act_drill",
        choiceId: null,
        outcome: 2,
        effects: [{ kind: "health", amount: -20 }],
      },
      t,
    );
    expect(out).toBe('life.act_drill.outcome_3{"health":20}');
  });

  it("un choix utilise sa clé de choix", () => {
    const out = renderLog(
      {
        kind: "event_outcome",
        eventId: "illness",
        choiceId: "rest",
        outcome: 0,
        effects: [{ kind: "health", amount: -3 }],
      },
      t,
    );
    expect(out).toBe('life.illness.rest.outcome_1{"health":3}');
  });

  it("les frais d'université ajoutent une ligne", () => {
    const out = renderLog(
      {
        kind: "event_outcome",
        eventId: "study",
        choiceId: "study_codex",
        outcome: 0,
        effects: [{ kind: "tuition", payer: "family", amount: 24 }],
      },
      t,
    );
    const lines = out.split("\n");
    expect(lines).toHaveLength(2);
    expect(lines[1]).toBe('education.tuition.family{"amount":24}');
  });
});
