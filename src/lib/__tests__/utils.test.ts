import { describe, expect, it } from 'vitest';

import { cn } from '@/lib/utils';

describe('cn', () => {
  it('resolves Tailwind conflicts in favour of the last class', () => {
    expect(cn('p-2', 'p-4')).toBe('p-4');
  });

  it('drops falsy conditions', () => {
    const active = false;
    const missing = undefined;
    expect(cn('bg-card', active && 'bg-primary', missing, 'rounded-lg')).toBe('bg-card rounded-lg');
  });
});
