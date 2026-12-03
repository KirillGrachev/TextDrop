import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { TitleBar } from '@/components/TitleBar';

// jsdom has no __TAURI_INTERNALS__: the browser title bar hides the window buttons.
describe('TitleBar in the browser demo', () => {
  it('shows the title and renders no window controls', () => {
    render(<TitleBar title="TextDrop" />);
    expect(screen.getByText('TextDrop')).toBeInTheDocument();
    expect(screen.queryByRole('button')).toBeNull();
  });
});
