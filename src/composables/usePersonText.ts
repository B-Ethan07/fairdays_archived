import { useI18n } from "vue-i18n";

export type Look = { hair: string; eyes: string; skin: string };
export type Human = {
  name: string;
  gender: "male" | "female";
  age: number;
  alive: boolean;
  appearance: Look;
};

export function usePersonText() {
  const { t } = useI18n();

  const describeLook = (a: Look) =>
    t("appearance.description", {
      hair: t(`appearance.hair.${a.hair}`),
      eyes: t(`appearance.eyes.${a.eyes}`),
      skin: t(`appearance.skin.${a.skin}`),
    });

  const deceased = (h: Human) =>
    h.alive ? "" : t(`birth.person_deceased_${h.gender}`);

  /** Ligne complète : nom, âge, état, apparence. */
  const summary = (h: Human) =>
    t("birth.person_summary", {
      name: h.name,
      age: h.age,
      state: deceased(h),
      appearance: describeLook(h.appearance),
    });

  /** Ligne courte : « Nom, 34 (deceased) ». */
  const shortLabel = (h: Human) => `${h.name}, ${h.age}${deceased(h)}`;

  return { describeLook, summary, shortLabel };
}
