import type {
  CareerEvent,
  Effect,
  EducationEvent,
  EventOutcome,
  LifeLog,
} from "../engine";

export type Translate = (
  key: string,
  named?: Record<string, string | number>,
) => string;

/** Variables de texte d'un résultat. Valeurs absolues : le texte dit « perd » ou « gagne ». */
function effectArgs(effects: Effect[]): Record<string, number> {
  const args: Record<string, number> = {};
  for (const e of effects) {
    if (
      e.kind === "health" ||
      e.kind === "money" ||
      e.kind === "reputation" ||
      e.kind === "family_estate"
    ) {
      args[e.kind] = Math.abs(e.amount);
    } else if (e.kind === "stat") {
      args[e.stat] = Math.abs(e.amount);
    }
  }
  return args;
}

function outcomeText(log: EventOutcome, t: Translate): string {
  const n = log.outcome + 1;
  const key = log.choiceId
    ? `life.${log.eventId}.${log.choiceId}.outcome_${n}`
    : `life.${log.eventId}.outcome_${n}`;
  const lines = [t(key, effectArgs(log.effects))];
  for (const e of log.effects) {
    if (e.kind === "tuition") {
      lines.push(t(`education.tuition.${e.payer}`, { amount: e.amount }));
    }
  }
  return lines.join("\n");
}

function careerText(e: CareerEvent, t: Translate): string {
  switch (e.kind) {
    case "apprentice_income":
      return t("event.apprenticeship_income", { amount: e.amount });
    case "income":
      return t("event.career_income", { amount: e.amount });
    case "promoted":
      return t("event.career_promotion", {
        career: t(`careers.${e.career}.name`),
        rank: t(`careers.${e.career}.ranks.${e.rank}`),
      });
    case "promotion_blocked":
      return t("event.career_blocked", {
        career: t(`careers.${e.career}.name`),
        rank: t(`careers.${e.career}.ranks.${e.rank}`),
      });
    case "fired":
      return t("event.career_fired", { career: t(`careers.${e.career}.name`) });
  }
}

function educationText(e: EducationEvent, t: Translate): string {
  switch (e.kind) {
    case "enrolled":
      return t(`education.enrolled.${e.stage}.${e.culture}`);
    case "school_gain":
      return t("education.school_gain", {
        stat: t(`stats.${e.stat}.name`),
        gain: e.gain,
        value: e.value,
      });
    case "expelled":
      return t(`education.expelled.${e.stage}`);
    case "diploma_earned":
      return t(`education.diploma.level_${e.level}`, {
        filiere: t(`education.filieres.${e.filiere}`),
      });
  }
}

/** Phrase affichée pour un fait du moteur. */
export function renderLog(log: LifeLog, t: Translate): string {
  switch (log.kind) {
    case "player_died":
      return t("event.player_died", { age: log.age });
    case "parent_died":
      return t(`event.parent_died.${log.gender}`, {
        name: log.name,
        age: log.age,
      });
    case "sibling_died":
      return t(`event.sibling_died.${log.gender}`, {
        name: log.name,
        age: log.age,
      });
    case "sibling_born":
      return t(`event.sibling_born.${log.gender}`, { name: log.name });
    case "inherited":
      return t(
        log.heirs === 1 ? "event.inherited.one" : "event.inherited.other",
        {
          total: log.total,
          heirs: log.heirs,
          share: log.share,
        },
      );
    case "stat_improved":
      return t("event.stat_improved", {
        stat: t(`stats.${log.stat}.name`),
        gain: log.gain,
        value: log.value,
      });
    case "stat_at_max":
      return t("event.stat_at_max", { stat: t(`stats.${log.stat}.name`) });
    case "career":
      return careerText(log.event, t);
    case "education":
      return educationText(log.event, t);
    case "event_outcome":
      return outcomeText(log, t);
  }
}
