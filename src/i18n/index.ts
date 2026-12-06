import { createI18n } from "vue-i18n";
type Dict = { [key: string]: unknown };

const files = import.meta.glob<Dict>("./locales/**/*.json", {
  eager: true,
  import: "default",
});

const isDict = (v: unknown): v is Dict =>
  typeof v === "object" && v !== null && !Array.isArray(v);

/** Fusion profonde : plusieurs fichiers partagent le préfixe `life`. */
function merge(target: Dict, source: Dict): Dict {
  for (const [key, value] of Object.entries(source)) {
    const current = target[key];
    if (isDict(value) && isDict(current)) merge(current, value);
    else target[key] = structuredClone(value);
  }
  return target;
}

/** locale -> messages. Le dossier (`en`, `fr`) donne la langue. */
export const messages: Record<string, Dict> = {};
for (const [path, content] of Object.entries(files)) {
  const locale = path.split("/")[2];
  messages[locale] = merge(messages[locale] ?? {}, content);
}

export const i18n = createI18n({
  legacy: false,
  locale: "en",
  fallbackLocale: "en",
  messages,
} as never);
