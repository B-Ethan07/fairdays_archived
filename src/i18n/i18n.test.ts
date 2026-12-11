import { describe, it, expect } from "vitest";
import { messages } from "./index";
import { STATS } from "../engine/core/stats";
import { allCareers } from "../engine/life/career";
import { eventDefs } from "../engine/life/events";
import { activityDefs } from "../engine/life/activities";
import { interactionDefs } from "../engine/life/interactions";

type Dict = Record<string, unknown>;

function keysOf(obj: Dict, prefix = ""): string[] {
  return Object.entries(obj).flatMap(([k, v]) => {
    const path = prefix ? `${prefix}.${k}` : k;
    return typeof v === "object" && v !== null
      ? keysOf(v as Dict, path)
      : [path];
  });
}

const en = new Set(keysOf(messages.en));
const fr = new Set(keysOf(messages.fr));
const has = (key: string) => en.has(key);

describe("traductions (en)", () => {
  it("stats et métiers ont leurs textes", () => {
    for (const s of STATS) expect(has(`stats.${s}.name`)).toBe(true);
    for (const c of allCareers()) {
      expect(has(`careers.${c.id}.name`), c.id).toBe(true);
      for (const r of c.ranks) {
        expect(has(`careers.${c.id}.ranks.${r.id}`), `${c.id}.${r.id}`).toBe(
          true,
        );
      }
    }
  });

  it("chaque événement et activité a ses textes", () => {
    const missing: string[] = [];
    const need = (key: string) => {
      if (!has(key)) missing.push(key);
    };
    for (const def of eventDefs()) {
      if (def.choices.length === 0) {
        def.outcomes.forEach((_, i) => need(`life.${def.id}.outcome_${i + 1}`));
      } else {
        need(`life.${def.id}.prompt`);
        for (const c of def.choices) {
          need(`life.${def.id}.${c.id}.label`);
          c.outcomes.forEach((_, i) =>
            need(`life.${def.id}.${c.id}.outcome_${i + 1}`),
          );
        }
      }
    }
    for (const { def } of interactionDefs()) {
      need(`life.${def.id}.label`);
      def.outcomes.forEach((_, i) => need(`life.${def.id}.outcome_${i + 1}`));
    }
    for (const def of activityDefs()) {
      need(`life.${def.id}.label`);
      def.outcomes.forEach((_, i) => need(`life.${def.id}.outcome_${i + 1}`));
    }
    expect(missing).toEqual([]);
  });

  it("l'interface a ses clés", () => {
    const used = [
      "ui.year_header",
      "ui.no_event",
      "ui.game_over",
      "ui.new_game",
      "ui.train",
      "ui.activity",
      "ui.work_hard",
      "ui.study_hard",
      "ui.advance",
      "ui.none",
      "event.player_died",
      "event.stat_at_max",
      "event.stat_improved",
      "event.inherited.one",
      "event.inherited.other",
      "careers.none",
      "education.no_diplomas",
      "education.diploma_label",
      "education.level.1",
      "education.level.2",
      "education.stage.none",
      "education.stage.primary",
      "education.stage.secondary",
      "education.stage.university",
      "character_sheet.title",
      "character_sheet.stats",
      "character_sheet.yes",
      "character_sheet.no",
      "character_sheet.age",
      "character_sheet.health",
      "character_sheet.money",
      "character_sheet.reputation",
      "character_sheet.family_estate",
      "character_sheet.culture",
      "character_sheet.subculture",
      "character_sheet.class",
      "character_sheet.education",
      "character_sheet.track",
      "character_sheet.school_performance",
      "character_sheet.diplomas",
      "character_sheet.profession",
      "character_sheet.rank",
      "character_sheet.experience",
      "character_sheet.married",
      "character_sheet.apprenticed",
      "character_sheet.graduated",
    ];
    expect(used.filter((k) => !has(k))).toEqual([]);
  });
});

describe.skip("traductions (fr) : à activer quand le français sera prêt", () => {
  it("fr couvre toutes les clés de en", () => {
    expect([...en].filter((k) => !fr.has(k))).toEqual([]);
  });
});
