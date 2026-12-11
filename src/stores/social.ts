import { defineStore } from "pinia";
import { computed, ref, watch } from "vue";
import {
  availableInteractions,
  childrenOf,
  tieOf,
  type Person,
  type PersonId,
} from "../engine";
import { useGameStore } from "./game";

export const useSocialStore = defineStore("social", () => {
  const store = useGameStore();
  /** Personne dont le profil est ouvert. */
  const profileId = ref<PersonId | null>(null);

  const friends = computed<Person[]>(() => {
    const g = store.game;
    return g ? g.friends.map((id) => g.people[id]) : [];
  });
  const interactionsLeft = computed(() => store.game?.interactionsLeft ?? 0);

  const tie = (person: Person) =>
    store.game ? tieOf(store.game, person) : null;
  const bondOf = (person: Person) => store.game?.bonds[person.id] ?? 0;

  /** Profil ouvert : la personne, son lien, ses interactions et ses enfants (les petits-enfants du joueur). */
  const profile = computed(() => {
    const g = store.game;
    const person = g && profileId.value ? g.people[profileId.value] : undefined;
    if (!g || !person) return null;
    return {
      person,
      tie: tieOf(g, person),
      bond: g.bonds[person.id] ?? 0,
      interactions: availableInteractions(g, person.id),
      children: childrenOf(g.people, person.id),
    };
  });

  const openProfile = (id: PersonId) => {
    profileId.value = id;
  };
  const closeProfile = () => {
    profileId.value = null;
  };

  // Nouvelle partie : plus de profil ouvert.
  watch(
    () => store.game,
    () => closeProfile(),
  );

  return {
    friends,
    interactionsLeft,
    profile,
    tie,
    bondOf,
    openProfile,
    closeProfile,
  };
});
