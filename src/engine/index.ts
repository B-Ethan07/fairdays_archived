export {
  createGame,
  nextYear,
  resolveEventChoice,
  pendingChoices,
  pendingEventDef,
  isOver,
  canTrain,
  canWorkHard,
  canStudyHard,
  type Game,
  type YearOptions,
} from "./life/game";
export { activityDefs, availableActivities } from "./life/activities";
export {
  rankId,
  isEmployed,
  careerData,
  type CareerEvent,
} from "./life/career";
export type { EducationEvent } from "./life/education";
export type { LifeLog, EventOutcome } from "./life/log";
export type { EventDef, Choice, Condition, Effect } from "./life/schema";
export type { Character } from "./people/character";
export type { Person, PersonId } from "./people/person";
export { familyOf } from "./people/relations";
export { continueAs, heirsOf } from "./life/heritage";
export { CULTURES, type CultureId } from "./world/names";
export { mulberry32, type Rng } from "./core/rng";
export { STATS, type Stat, type Stats } from "./core/stats";
export { classData } from "./world/social";
export {
  interact,
  availableInteractions,
  type InteractionDef,
} from "./life/interactions";
export { MAX_FRIENDS, INTERACTIONS_PER_YEAR, tieOf } from "./life/family";
export { childrenOf, type Tie } from "./people/relations";
