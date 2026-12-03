import { screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it } from 'vitest';

import { CatalogView } from '@/features/catalog/CatalogView';
import { useAppStore } from '@/store/useAppStore';
import { renderWithProviders } from '@/test/utils';

describe('CatalogView', () => {
  // The unlock is session state in a module-level store: leave it armed.
  beforeEach(() => {
    useAppStore.getState().lockNsfw();
  });

  it('reads the category filter from the URL on first render', async () => {
    renderWithProviders(<CatalogView />, { route: '/catalog?cat=3' });
    await waitFor(() => expect(screen.getByTestId('catalog-range')).toHaveTextContent('of 1'));
    expect(screen.getByRole('button', { name: 'Open Table flip' })).toBeInTheDocument();
  });

  /**
   * Regression: the category id used to be captured once into useState, so a
   * navigation from an art card to `/catalog?cat=N` while the catalog was
   * already mounted kept the previous filter.
   */
  it('reacts to a category change in the URL after mount', async () => {
    const { rerender } = renderWithProviders(<CatalogView />, { route: '/catalog' });
    await waitFor(() => expect(screen.getByTestId('catalog-range')).toHaveTextContent('of 7'));
    rerender(<CatalogView />);
    await userEvent.click(screen.getByRole('button', { name: 'Trash Talk' }));
    await waitFor(() => expect(screen.getByTestId('catalog-range')).toHaveTextContent('of 1'));
  });

  it('ignores a malformed category parameter instead of querying id NaN', async () => {
    renderWithProviders(<CatalogView />, { route: '/catalog?cat=abc' });
    await waitFor(() => expect(screen.getByTestId('catalog-range')).toHaveTextContent('of 7'));
  });

  it('shows the search term from the URL', async () => {
    renderWithProviders(<CatalogView />, { route: '/catalog?q=good' });
    expect(screen.getByText('«good»')).toBeInTheDocument();
    await waitFor(() => expect(screen.getByTestId('catalog-range')).toHaveTextContent('of 1'));
  });

  it('opens the age gate instead of unlocking NSFW immediately', async () => {
    renderWithProviders(<CatalogView />);
    const toggle = screen.getByRole('switch', { name: /18\+/ });
    expect(toggle).toHaveAttribute('aria-checked', 'false');
    await userEvent.click(toggle);
    expect(screen.getByRole('dialog')).toBeInTheDocument();
    expect(toggle).toHaveAttribute('aria-checked', 'false');
  });

  /**
   * Regression: confirming the age closed the dialog but left the switch off,
   * so the 18+ section stayed hidden until the toggle was clicked again.
   */
  it('reveals the 18+ section once the age is confirmed', async () => {
    renderWithProviders(<CatalogView />);
    const toggle = screen.getByRole('switch', { name: /18\+/ });
    await userEvent.click(toggle);

    const dialog = screen.getByRole('dialog');
    await userEvent.type(screen.getByLabelText('Your age'), '21');
    await userEvent.click(screen.getByRole('button', { name: 'I am 18 or older' }));

    expect(dialog).not.toBeInTheDocument();
    expect(toggle).toHaveAttribute('aria-checked', 'true');
    await waitFor(() => expect(screen.getByTestId('catalog-range')).toHaveTextContent('of 8'));
  });
});
