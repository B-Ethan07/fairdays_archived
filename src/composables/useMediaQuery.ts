import { onScopeDispose, ref } from "vue";

/** Booléen réactif qui suit une media query. */
export function useMediaQuery(query: string) {
  const mql = window.matchMedia(query);
  const matches = ref(mql.matches);
  const update = (e: MediaQueryListEvent) => {
    matches.value = e.matches;
  };
  mql.addEventListener("change", update);
  onScopeDispose(() => mql.removeEventListener("change", update));
  return matches;
}
