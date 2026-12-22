import en from "../locales/en.json";
import ru from "../locales/ru.json";
import uk from "../locales/uk.json";
import type { Language } from "./types.js";

export type I18nKey = keyof typeof en;

export const LANGUAGES: ReadonlyArray<{ value: Language; label: string }> = [
  { value: "en", label: "English" },
  { value: "ru", label: "Русский" },
  { value: "uk", label: "Українська" },
];

const DICT: Record<Language, Record<I18nKey, string>> = {
  en,
  ru,
  uk,
};

export function normalizeLang(raw: unknown): Language {
  return raw === "ru" || raw === "uk" ? raw : "en";
}

export function t(key: I18nKey, lang: Language | string = "en"): string {
  const dict = DICT[normalizeLang(lang)] ?? en;
  return dict[key] ?? en[key] ?? key;
}
