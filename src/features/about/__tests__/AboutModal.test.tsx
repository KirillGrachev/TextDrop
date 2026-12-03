import { screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';

import { AboutModal } from '@/features/about/AboutModal';
import { renderWithProviders } from '@/test/utils';

describe('AboutModal', () => {
  it('shows the version and the licence, not the preferences', async () => {
    renderWithProviders(<AboutModal onClose={() => {}} />, { route: '/' });
    expect(await screen.findByText(/browser demo/)).toBeInTheDocument();
    expect(screen.getByText(/MIT License/)).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Colour scheme' })).not.toBeInTheDocument();
    expect(screen.queryByRole('switch', { name: 'Animations' })).not.toBeInTheDocument();
  });

  it('closes itself and opens the settings screen', async () => {
    const onClose = vi.fn();
    renderWithProviders(<AboutModal onClose={onClose} />, { route: '/' });
    await userEvent.click(await screen.findByRole('button', { name: 'Open settings' }));
    expect(onClose).toHaveBeenCalledOnce();
    expect(screen.getByTestId('location-probe')).toHaveTextContent('/settings');
  });
});
