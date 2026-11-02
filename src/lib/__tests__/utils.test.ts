import { describe, expect, it } from 'vitest';

import { cn } from '@/lib/utils';

describe('cn', () => {
  it('разрешает конфликты Tailwind в пользу последнего класса', () => {
    expect(cn('p-2', 'p-4')).toBe('p-4');
  });

  it('отбрасывает ложные условия', () => {
    expect(cn('bg-card', false && 'bg-primary', undefined, 'rounded-lg')).toBe('bg-card rounded-lg');
  });
});
