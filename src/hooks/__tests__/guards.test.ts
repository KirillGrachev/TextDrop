import { describe, expect, it } from 'vitest';

import { isValidId } from '@/hooks/useCatalog';
import { resolveTheme } from '@/hooks/useTheme';

describe('resolveTheme', () => {
  it('follows the OS preference only for "system"', () => {
    expect(resolveTheme('system', true)).toBe('dark');
    expect(resolveTheme('system', false)).toBe('light');
    expect(resolveTheme('light', true)).toBe('light');
    expect(resolveTheme('dark', false)).toBe('dark');
  });
});

describe('isValidId', () => {
  it('accepts positive integers only', () => {
    expect(isValidId(1)).toBe(true);
    expect(isValidId(42)).toBe(true);
  });

  it('rejects the values a malformed route can produce', () => {
    for (const value of [0, -1, 1.5, Number.NaN, Infinity]) {
      expect(isValidId(value)).toBe(false);
    }
  });
});
