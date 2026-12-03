import { describe, expect, it } from 'vitest';

import { formatCount } from '@/lib/format';

describe('formatCount', () => {
  it('renders numbers below a thousand verbatim', () => {
    expect(formatCount(0)).toBe('0');
    expect(formatCount(1)).toBe('1');
    expect(formatCount(999)).toBe('999');
  });

  it('compacts thousands to k with one decimal', () => {
    expect(formatCount(1000)).toBe('1k');
    expect(formatCount(12_400)).toBe('12.4k');
    expect(formatCount(12_000)).toBe('12k');
    expect(formatCount(999_499)).toBe('999.5k');
  });

  it('compacts millions to M', () => {
    expect(formatCount(1_500_000)).toBe('1.5M');
    expect(formatCount(2_000_000)).toBe('2M');
  });

  it('survives garbage input', () => {
    expect(formatCount(-5)).toBe('0');
    expect(formatCount(Number.NaN)).toBe('0');
  });
});
