import type { Person, PersonId } from "./person";

export type People = Record<PersonId, Person>;
export type Relation = "parent" | "sibling" | "spouse" | "child";
export type BirthRelation = Extract<Relation, "sibling" | "child">;
export type Tie = Relation | "friend";

/** Proximité de départ (0–100) du joueur avec chaque type de proche. */
export const BOND: Record<Tie, number> = {
  parent: 70,
  sibling: 50,
  spouse: 60,
  child: 80,
  friend: 40,
};

/** Lien de `other` envers `player`, ou null (grands-parents, oncles… pas suivis ici). */
export function relationOf(player: Person, other: Person): Relation | null {
  if (player.parentIds.includes(other.id)) return "parent";
  if (other.parentIds.includes(player.id)) return "child";
  if (player.spouseId === other.id) return "spouse";
  if (other.parentIds.some((id) => player.parentIds.includes(id)))
    return "sibling";
  return null;
}

const oldestFirst = (a: Person, b: Person) => b.age - a.age;

export const parentsOf = (people: People, person: Person): Person[] =>
  person.parentIds
    .map((id) => people[id])
    .filter((p): p is Person => p !== undefined);

export const spouseOf = (people: People, person: Person): Person | undefined =>
  person.spouseId ? people[person.spouseId] : undefined;

export const childrenOf = (people: People, id: PersonId): Person[] =>
  Object.values(people)
    .filter((p) => p.parentIds.includes(id))
    .sort(oldestFirst);

export const siblingsOf = (people: People, person: Person): Person[] =>
  Object.values(people)
    .filter((p) => relationOf(person, p) === "sibling")
    .sort(oldestFirst);

/** Famille proche d'une personne. Les petits-enfants : `childrenOf` sur le profil de l'enfant. */
export const familyOf = (people: People, person: Person) => ({
  parents: parentsOf(people, person),
  siblings: siblingsOf(people, person),
  spouse: spouseOf(people, person),
  children: childrenOf(people, person.id),
});

export const initialBonds = (
  player: Person,
  people: People,
): Record<PersonId, number> =>
  Object.fromEntries(
    Object.values(people).flatMap((p) => {
      const relation = relationOf(player, p);
      return relation ? [[p.id, BOND[relation]]] : [];
    }),
  );
