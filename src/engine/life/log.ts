import type { Stat } from "../core/stats";
import type { Gender } from "../world/names";
import type { BirthRelation, Tie } from "../people/relations";
import type { CareerEvent } from "./career";
import type { EducationEvent } from "./education";
import type { Effect } from "./schema";

export interface EventOutcome {
  kind: "event_outcome";
  eventId: string;
  /** null pour un événement passif ou une activité. */
  choiceId: string | null;
  /** Index du résultat tiré (à partir de 0). */
  outcome: number;
  /** Effets réellement appliqués (après plafonds). */
  effects: Effect[];
  /** Nom de la personne visée, pour une interaction. */
  targetName?: string;
}

export type LifeLog =
  | { kind: "player_died"; age: number }
  | {
      kind: "relative_died";
      relation: Tie;
      gender: Gender;
      name: string;
      age: number;
    }
  | {
      kind: "relative_born";
      relation: BirthRelation;
      gender: Gender;
      name: string;
    }
  | { kind: "friendship_ended"; name: string }
  | { kind: "inherited"; total: number; heirs: number; share: number }
  | { kind: "stat_improved"; stat: Stat; gain: number; value: number }
  | { kind: "stat_at_max"; stat: Stat }
  | { kind: "career"; event: CareerEvent }
  | { kind: "education"; event: EducationEvent }
  | EventOutcome;
