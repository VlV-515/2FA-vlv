/** Rules that need no screen. */
import texts from './texts.json';
import type { Kind, Language, Theme } from './types';

export type TextKey = keyof typeof texts;

/** A text in a language, with its `{values}` filled in. */
export function translate(language: Language, key: TextKey, values: Record<string, string | number> = {}): string {
  const text = texts[key][language === 'spanish' ? 1 : 0];
  return text.replace(/\{(\w+)\}/g, (hole, name: string) => String(values[name] ?? hole));
}

export const palette = (theme: Theme, light: boolean): 'dark' | 'light' =>
  theme === 'system' ? (light ? 'light' : 'dark') : theme;

/** Splits codes of an even length in two halves, easier to read and type. */
export function grouped(code: string, kind: Kind): string {
  const half = code.length / 2;
  return kind === 'steam' || code.length < 6 || code.length % 2 ? code : `${code.slice(0, half)} ${code.slice(half)}`;
}

export type Urgency = 'calm' | 'soon' | 'now';
export const urgency = (seconds: number): Urgency => (seconds <= 5 ? 'now' : seconds <= 10 ? 'soon' : 'calm');

/** Position of the dragged row, from the pointer and the middles of the other rows. */
export const dropIndex = (y: number, middles: number[]): number => middles.filter((middle) => middle < y).length;

/** The tab that a key moves to, as in any list of tabs. */
export function nextTab<T>(tabs: readonly T[], current: T, key: string): T | undefined {
  const index = tabs.indexOf(current);
  const last = tabs.length - 1;
  const target = { ArrowDown: index === last ? 0 : index + 1, ArrowUp: index === 0 ? last : index - 1, Home: 0, End: last }[key];
  return target === undefined ? undefined : tabs[target];
}
