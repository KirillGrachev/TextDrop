import { describe, expect, it } from 'vitest';

import { toGamePayload } from '@/lib/artPayload';

describe('toGamePayload', () => {
  it('склеивает строки блочного арта одиночными пробелами', () => {
    expect(toGamePayload('▒▒█▒▒\n▒█▀█▒\n▒▒▒▒')).toBe('▒▒█▒▒ ▒█▀█▒ ▒▒▒▒');
  });

  it('сохраняет пробелы внутри строк (коты и предложения)', () => {
    expect(toGamePayload(' /\\_/\\\n ( o.o )\n  > ^ <')).toBe('/\\_/\\ ( o.o ) > ^ <');
    expect(toGamePayload('Good game everyone!')).toBe('Good game everyone!');
  });

  it('убирает пустые края и хвостовые пробелы строк', () => {
    expect(toGamePayload('\n  a  \n b \n\n')).toBe('a b');
    expect(toGamePayload('   \n  ')).toBe('');
  });
});
