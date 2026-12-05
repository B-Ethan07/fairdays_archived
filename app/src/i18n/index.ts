import { createI18n } from "vue-i18n";

export type Locale = "en" | "fr";
export const LOCALES: Locale[] = ["en", "fr"];

type Messages = { [key: string]: string | Messages };

/**
 * Fusion profonde : plusieurs fichiers partagent un préfixe (`life.*`, `event.*`,
 * `education.*`). En cas de clé en double, le dernier fichier chargé l'emporte.
 */
function merge(target: Messages, source: Messages): Messages {
  for (const [key, value] of Object.entries(source)) {
    if (typeof value === "string") {
      target[key] = value;
    } else {
      const current = target[key];
      target[key] = merge(typeof current === "object" ? current : {}, value);
    }
  }
  return target;
}

// Tous les JSON de src/i18n/locales/<lang>/**.json, fusionnés par langue.
const files = import.meta.glob<Messages>("./locales/*/**/*.json", {
  eager: true,
  import: "default",
});

const messages: Record<Locale, Messages> = { en: {}, fr: {} };
for (const [path, content] of Object.entries(files)) {
  const lang = /\/locales\/([^/]+)\//.exec(path)?.[1] as Locale | undefined;
  if (lang && lang in messages) merge(messages[lang], content);
}

const STORAGE_KEY = "fairdays.locale";

function initialLocale(): Locale {
  try {
    const saved = localStorage.getItem(STORAGE_KEY);
    if (saved === "en" || saved === "fr") return saved;
  } catch {
    // stockage indisponible : on retombe sur la langue du navigateur
  }
  return navigator.language.toLowerCase().startsWith("fr") ? "fr" : "en";
}

const i18n = createI18n({
  legacy: false,
  locale: initialLocale(),
  fallbackLocale: "en",
  messages,
  missingWarn: import.meta.env.DEV,
  fallbackWarn: false,
});

export function setLocale(locale: Locale): void {
  i18n.global.locale.value = locale;
  try {
    localStorage.setItem(STORAGE_KEY, locale);
  } catch {
    // non bloquant
  }
}

export default i18n;
