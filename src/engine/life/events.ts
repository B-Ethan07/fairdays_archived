import healthRaw from "../data/events/health.json";
import familyRaw from "../data/events/family.json";
import workRaw from "../data/events/work.json";
import magicRaw from "../data/events/magic.json";
import worldRaw from "../data/events/world.json";
import careerRaw from "../data/events/career.json";
import educationRaw from "../data/events/education.json";
import { holds } from "./conditions";
import type { Game } from "./game";
import { loadEventDefs, type Choice, type EventDef } from "./schema";

const EVENTS: readonly EventDef[] = loadEventDefs([
  healthRaw,
  familyRaw,
  workRaw,
  magicRaw,
  worldRaw,
  careerRaw,
  educationRaw,
]);

export const eventDefs = (): readonly EventDef[] => EVENTS;

export const eventDef = (id: string): EventDef | undefined =>
  EVENTS.find((d) => d.id === id);

/** Choix dont toutes les conditions sont remplies, dans l'ordre du JSON. */
export function availableChoices(def: EventDef, game: Game): Choice[] {
  return def.choices.filter((c) => c.requires.every((r) => holds(r, game)));
}

/** Un événement peut-il se produire maintenant ? */
export function isAvailable(def: EventDef, game: Game): boolean {
  const age = game.player.person.age;
  if (age < def.minAge || (def.maxAge !== null && age > def.maxAge))
    return false;

  const last: number | undefined = game.eventHistory[def.id];
  if (last !== undefined && (def.once || age - last < def.cooldown))
    return false;

  if (!def.conditions.every((c) => holds(c, game))) return false;
  return def.choices.length === 0 || availableChoices(def, game).length > 0;
}
