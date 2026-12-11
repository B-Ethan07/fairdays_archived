import { weightedPick, type Rng } from "../core/rng";
import { addStat } from "../core/stats";
import type { Person } from "../people/person";
import {
  beginApprenticeship,
  ENTRY_RANK,
  familyTrade,
  graduate,
  isApprentice,
  quit,
  startCareer,
} from "./career";
import {
  addCertificate,
  chooseTrack,
  leave,
  startUniversity,
} from "./education";
import { universityFundingFor } from "./conditions";
import { befriend, marry, removeFriend, shiftBond } from "./family";
import type { Game } from "./game";
import type { EventOutcome } from "./log";
import type { Effect, Outcome } from "./schema";

export const HEALTH_MAX = 100;

const clamp = (v: number, lo: number, hi: number) =>
  Math.min(hi, Math.max(lo, v));

/**
 * Applique un effet et renvoie ce qui a réellement changé.
 * Les plafonds (santé, argent) sont appliqués ici, donc le journal reflète la réalité.
 * `target` : la personne visée par une interaction (effets `bond` et `end_friendship`).
 */
export function applyEffect(
  game: Game,
  effect: Effect,
  rng: Rng,
  target?: Person,
): Effect {
  const p = game.player;
  switch (effect.kind) {
    case "health": {
      const before = p.health;
      p.health = clamp(p.health + effect.amount, 0, HEALTH_MAX);
      return { kind: "health", amount: p.health - before };
    }
    case "money": {
      // L'argent ne passe jamais sous zéro à cause d'un événement.
      const applied = Math.max(effect.amount, -Math.max(p.money, 0));
      p.money += applied;
      return { kind: "money", amount: applied };
    }
    case "reputation":
      p.reputation += effect.amount;
      return effect;
    case "family_estate": {
      // Le patrimoine ne passe jamais sous zéro.
      const applied = Math.max(effect.amount, -Math.max(p.family.estate, 0));
      p.family.estate += applied;
      return { kind: "family_estate", amount: applied };
    }
    case "bond":
      return {
        kind: "bond",
        amount: target ? shiftBond(game, target.id, effect.amount) : 0,
      };
    case "stat": {
      const before = p.stats[effect.stat];
      p.stats = addStat(p.stats, effect.stat, effect.amount);
      return {
        kind: "stat",
        stat: effect.stat,
        amount: p.stats[effect.stat] - before,
      };
    }
    case "set_flag":
      if (!game.flags.includes(effect.flag)) game.flags.push(effect.flag);
      return effect;
    case "clear_flag":
      game.flags = game.flags.filter((f) => f !== effect.flag);
      return effect;
    case "marry":
      marry(game, rng);
      return effect;
    case "befriend":
      return { kind: "friend_made", name: befriend(game, rng).name };
    case "end_friendship":
      if (target) removeFriend(game, target.id);
      return effect;
    case "apprentice":
      // L'apprentissage remplace l'école et prend le métier de la famille.
      leave(p.education);
      beginApprenticeship(p.career, familyTrade(p.class));
      return effect;
    case "graduate":
      if (isApprentice(p.career) && p.career.career) {
        addCertificate(p.education, p.career.career);
      }
      graduate(p.career);
      return effect;
    case "start_career":
      startCareer(p.career, effect.career, ENTRY_RANK, p.class);
      return effect;
    case "quit_career":
      quit(p.career);
      return effect;
    case "choose_track":
      chooseTrack(p.education, p.culture, effect.filiere);
      return effect;
    case "leave_school":
      leave(p.education);
      return effect;
    case "start_university": {
      const funding = universityFundingFor(game, effect.filiere);
      if (!funding) return effect;
      if (!startUniversity(p.education, p.culture, effect.filiere))
        return effect;
      if (funding.payer === "family") p.family.estate -= funding.amount;
      if (funding.payer === "player") p.money -= funding.amount;
      quit(p.career);
      return { kind: "tuition", payer: funding.payer, amount: funding.amount };
    }
    case "tuition":
    case "friend_made":
      return effect;
  }
}

/** Tire un résultat selon ses poids et applique ses effets. */
export function applyOutcome(
  game: Game,
  eventId: string,
  choiceId: string | null,
  outcomes: Outcome[],
  rng: Rng,
  target?: Person,
): EventOutcome {
  const indexes = outcomes.map((_, i) => i);
  const index = weightedPick(rng, indexes, (i) => outcomes[i].weight);
  const effects = outcomes[index].effects.map((e) =>
    applyEffect(game, e, rng, target),
  );
  return {
    kind: "event_outcome",
    eventId,
    choiceId,
    outcome: index,
    effects,
    ...(target ? { targetName: target.name } : {}),
  };
}
