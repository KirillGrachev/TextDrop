import { screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it } from 'vitest';

import { resetDemoCatalog } from '@/api/demo/demoBackend';
import { HomeView } from '@/features/home/HomeView';
import { renderWithProviders } from '@/test/utils';

describe('HomeView', () => {
  beforeEach(() => {
    resetDemoCatalog();
  });

  it('shows the popular rail from the catalog', async () => {
    renderWithProviders(<HomeView />, { route: '/' });
    expect(await screen.findByRole('button', { name: 'Open Cat' })).toBeInTheDocument();
  });

  it('sends the hero search to the catalog with the term in the URL', async () => {
    renderWithProviders(<HomeView />, { route: '/' });
    const field = screen.getByPlaceholderText('Search arts...');
    await userEvent.type(field, 'good game');
    await userEvent.keyboard('{Enter}');
    await waitFor(() =>
      expect(screen.getByTestId('location-probe')).toHaveTextContent('/catalog?q=good%20game'),
    );
  });

  it('focuses the hero field on Ctrl+K without leaving Home', async () => {
    renderWithProviders(<HomeView />, { route: '/' });
    await userEvent.keyboard('{Control>}k{/Control}');
    expect(screen.getByPlaceholderText('Search arts...')).toHaveFocus();
    expect(screen.getByTestId('location-probe')).toHaveTextContent('/');
  });
});
