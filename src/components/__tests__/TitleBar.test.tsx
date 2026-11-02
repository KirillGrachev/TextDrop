import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { TitleBar } from '@/components/TitleBar';

// В jsdom нет __TAURI_INTERNALS__: титул-бар браузера прячет кнопки окна.
describe('TitleBar в демо-режиме браузера', () => {
  it('показывает название и не рисует кнопки управления окном', () => {
    render(<TitleBar title="TextDrop" />);
    expect(screen.getByText('TextDrop')).toBeInTheDocument();
    expect(screen.queryByRole('button')).toBeNull();
  });
});
