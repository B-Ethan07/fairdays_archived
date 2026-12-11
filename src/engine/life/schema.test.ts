import { describe, it, expect } from "vitest";
import { eventDefs } from "./events";
import { activityDefs } from "./activities";
import { careerData } from "./career";
import { filiereStat } from "./education";
import { interactionDefs } from "./interactions";
import type { EventDef } from "./schema";

function refs(def: EventDef) {
  const careers: string[] = [];
  const filieres: string[] = [];
  const conditions = [
    ...def.conditions,
    ...def.choices.flatMap((c) => c.requires),
  ];
  const effects = [
    ...def.outcomes,
    ...def.choices.flatMap((c) => c.outcomes),
  ].flatMap((o) => o.effects);
  for (const c of conditions) {
    if (c.kind === "career_in" || c.kind === "career_not_in")
      careers.push(...c.ids);
    if (c.kind === "can_enter") careers.push(c.career);
    if (
      c.kind === "diploma" ||
      c.kind === "track_open" ||
      c.kind === "not_on_track" ||
      c.kind === "can_start_university"
    )
      filieres.push(c.filiere);
  }
  for (const e of effects) {
    if (e.kind === "start_career") careers.push(e.career);
    if (e.kind === "choose_track" || e.kind === "start_university")
      filieres.push(e.filiere);
    if (e.kind === "tuition")
      throw new Error(`${def.id} : tuition dans le JSON`);
  }
  return { careers, filieres };
}

describe("données d'événements", () => {
  it("chargent sans erreur et les ids sont uniques", () => {
    const ids = [
      ...eventDefs(),
      ...activityDefs(),
      ...interactionDefs().map((i) => i.def),
    ].map((d) => d.id);
    expect(new Set(ids).size).toBe(ids.length);
  });

  it("les références aux métiers et filières existent", () => {
    for (const def of [
      ...eventDefs(),
      ...activityDefs(),
      ...interactionDefs().map((i) => i.def),
    ]) {
      const r = refs(def);
      for (const id of r.careers)
        expect(careerData(id), `${def.id} : métier ${id}`).toBeDefined();
      for (const f of r.filieres)
        expect(() => filiereStat(f), `${def.id} : filière ${f}`).not.toThrow();
    }
  });
});
