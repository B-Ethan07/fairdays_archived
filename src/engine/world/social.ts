import { getCulture, type ClassData } from "./world";
import type { CultureId } from "./names";

/** Données d'une classe sociale (poids, rang, patrimoine) pour une culture. */
export function classData(culture: CultureId, classId: string): ClassData {
  const cls = getCulture(culture).classes.find((c) => c.id === classId);
  if (!cls) throw new Error(`classe '${classId}' inconnue pour ${culture}`);
  return cls;
}
