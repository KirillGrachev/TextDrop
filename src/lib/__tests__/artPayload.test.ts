import { describe, expect, it } from 'vitest';

import { toGamePayload } from '@/lib/artPayload';

describe('toGamePayload', () => {
  it('joins block-art lines with single spaces', () => {
    expect(toGamePayload('▒▒█▒▒\n▒█▀█▒\n▒▒▒▒')).toBe('▒▒█▒▒ ▒█▀█▒ ▒▒▒▒');
  });

  it('keeps the spaces inside a line (cats and sentences)', () => {
    expect(toGamePayload(' /\\_/\\\n ( o.o )\n  > ^ <')).toBe('/\\_/\\ ( o.o ) > ^ <');
    expect(toGamePayload('Good game everyone!')).toBe('Good game everyone!');
  });

  it('drops empty edges and trailing spaces', () => {
    expect(toGamePayload('\n  a  \n b \n\n')).toBe('a b');
    expect(toGamePayload('   \n  ')).toBe('');
  });
});
