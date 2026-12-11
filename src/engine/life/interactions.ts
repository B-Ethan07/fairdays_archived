import raw from "../data/interactions.json";
import type { Rng } from "../core/rng";
import type { PersonId } from "../people/person";
import type { Tie } from "../people/relations";
import { applyOutcome } from "./effects";
import { isAvailable } from "./events";
import { tieOf } from "./family";
import type { Game } from "./game";
import type { EventOutcome } from "./log";
import { parseEventDef, type EventDef } from "./schema";

interface RawInteraction {
  id: string;
  relations: Tie[];
  min_bond?: number;
  max_bond?: number;
}

/** Une interaction est un événement (âge, conditions, résultats) avec des règles de lien en plus. */
export interface InteractionDef {
  def: EventDef;
  relations: Tie[];
  minBond: number;
  maxBond: number;
}

const INTERACTIONS: readonly InteractionDef[] = (
  raw as unknown as RawInteraction[]
).map((r) => ({
  def: parseEventDef(r),
  relations: r.relations,
  minBond: r.min_bond ?? 0,
  maxBond: r.max_bond ?? 100,
}));

export const interactionDefs = (): readonly InteractionDef[] => INTERACTIONS;

/** Interactions possibles avec cette personne maintenant (aucune sans budget ni si un choix attend). */
export function availableInteractions(
  game: Game,
  personId: PersonId,
): InteractionDef[] {
  const person = game.people[personId];
  const tie = person?.alive ? tieOf(game, person) : null;
  if (!tie || game.interactionsLeft <= 0 || game.pendingEvent !== null)
    return [];
  if (!game.player.person.alive) return [];

  const bond = game.bonds[personId] ?? 0;
  return INTERACTIONS.filter(
    (i) =>
      i.relations.includes(tie) &&
      bond >= i.minBond &&
      bond <= i.maxBond &&
      isAvailable(i.def, game),
  );
}

/** Joue l'interaction si elle est disponible (budget -1). Renvoie null sinon. */
export function interact(
  game: Game,
  rng: Rng,
  personId: PersonId,
  interactionId: string,
): EventOutcome | null {
  const item = availableInteractions(game, personId).find(
    (i) => i.def.id === interactionId,
  );
  if (!item) return null;

  game.interactionsLeft -= 1;
  if (!game.socialized.includes(personId)) game.socialized.push(personId);
  return applyOutcome(
    game,
    item.def.id,
    null,
    item.def.outcomes,
    rng,
    game.people[personId],
  );
}
