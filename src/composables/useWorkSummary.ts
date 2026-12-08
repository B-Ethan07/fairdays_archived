import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { isEmployed, rankId, type Character } from "../engine";

/** Textes du parcours scolaire et de la carrière, partagés par la fiche et le panneau travail. */
export function useWorkSummary(character: () => Character) {
  const { t } = useI18n();

  return computed(() => {
    const p = character();
    const careerId = p.career.career;
    const rank = rankId(p.career);

    const diplomas =
      p.education.diplomas.length === 0
        ? t("education.no_diplomas")
        : p.education.diplomas
            .map((d) =>
              t("education.diploma_label", {
                filiere: t(`education.filieres.${d.filiere}`),
                level: t(`education.level.${d.level}`),
              }),
            )
            .join(", ");

    return {
      stage: t(`education.stage.${p.education.stage}`),
      track:
        p.education.stage !== "none" && p.education.filiere
          ? t(`education.filieres.${p.education.filiere}`)
          : "-",
      diplomas,
      profession:
        careerId && isEmployed(p.career)
          ? t(`careers.${careerId}.name`)
          : t("careers.none"),
      rank: careerId && rank ? t(`careers.${careerId}.ranks.${rank}`) : "-",
    };
  });
}
