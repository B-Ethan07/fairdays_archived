import activitiesRaw from "../data/activities.json";
import type { Rng } from "../core/rng";
import { applyOutcome } from "./effects";
import { isAvailable } from "./events";
import type { Game } from "./game";
import type { EventOutcome } from "./log";
import { loadEventDefs, type EventDef } from "./schema";

const ACTIVITIES: readonly EventDef[] = loadEventDefs([activitiesRaw]);

export const activityDefs = (): readonly EventDef[] => ACTIVITIES;

export const activityDef = (id: string): EventDef | undefined =>
  ACTIVITIES.find((d) => d.id === id);

/** Activités proposées maintenant (aucune si la partie est finie ou un choix attend). */
export function availableActivities(game: Game): EventDef[] {
  if (!game.player.person.alive || game.pendingEvent !== null) return [];
  return ACTIVITIES.filter((d) => isAvailable(d, game));
}

/** Exécute l'activité si elle est disponible. Renvoie null sinon. */
export function performActivity(
  game: Game,
  rng: Rng,
  id: string,
): EventOutcome | null {
  const def = activityDef(id);
  if (!def || !isAvailable(def, game)) return null;
  game.eventHistory[def.id] = game.player.person.age;
  return applyOutcome(game, def.id, null, def.outcomes, rng);
}
