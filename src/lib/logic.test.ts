import { describe, expect, it } from 'vitest';
import { dropIndex, grouped, nextTab, palette, translate, urgency } from './logic';
import texts from './texts.json';

describe('texts', () => {
  it('exist in both languages with the same values', () => {
    const holes = (text: string) => (text.match(/\{\w+\}/g) ?? []).sort();
    for (const [english, spanish] of Object.values(texts)) {
      expect(english && spanish).toBeTruthy();
      expect(holes(spanish)).toEqual(holes(english));
    }
  });
  it('fill in their values', () => {
    expect(translate('spanish', 'seconds', { n: 30 })).toBe('30 segundos');
    expect(translate('english', 'minutes')).toBe('{n} minutes');
  });
});

describe('palette', () => {
  it('follows macOS only when asked', () => {
    expect(palette('system', true)).toBe('light');
    expect(palette('system', false)).toBe('dark');
    expect(palette('dark', true)).toBe('dark');
    expect(palette('light', false)).toBe('light');
  });
});

describe('grouped', () => {
  it('splits even codes and leaves the rest', () => {
    expect(grouped('123456', 'totp')).toBe('123 456');
    expect(grouped('12345678', 'hotp')).toBe('1234 5678');
    expect(grouped('1234567', 'totp')).toBe('1234567');
    expect(grouped('1234', 'totp')).toBe('1234');
    expect(grouped('BCDFGH', 'steam')).toBe('BCDFGH');
  });
});

describe('urgency', () => {
  it('rises near the end', () => {
    expect([30, 11, 10, 6, 5, 1].map(urgency)).toEqual(['calm', 'calm', 'soon', 'soon', 'now', 'now']);
  });
});

describe('dropIndex', () => {
  it('counts the rows above the pointer', () => {
    expect([0, 25, 45, 99].map((y) => dropIndex(y, [20, 40, 60]))).toEqual([0, 1, 2, 3]);
  });
});

describe('nextTab', () => {
  it('wraps around and ignores other keys', () => {
    const tabs = ['a', 'b', 'c'];
    expect(nextTab(tabs, 'c', 'ArrowDown')).toBe('a');
    expect(nextTab(tabs, 'a', 'ArrowUp')).toBe('c');
    expect(nextTab(tabs, 'b', 'End')).toBe('c');
    expect(nextTab(tabs, 'b', 'x')).toBeUndefined();
  });
});
