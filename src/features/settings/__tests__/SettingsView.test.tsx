import { screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { Toaster } from 'sonner';
import { beforeEach, describe, expect, it } from 'vitest';

import { resetDemoCatalog } from '@/api/demo/demoBackend';
import { SettingsView } from '@/features/settings/SettingsView';
import { useAppStore } from '@/store/useAppStore';
import { renderWithProviders } from '@/test/utils';

describe('SettingsView', () => {
  beforeEach(() => {
    resetDemoCatalog();
    useAppStore.getState().setTheme('light');
    useAppStore.getState().setLanguage('en');
    useAppStore.getState().setAnimationsEnabled(true);
  });

  it('holds the interface preferences that used to sit in About', () => {
    renderWithProviders(<SettingsView />, { route: '/settings' });
    expect(screen.getByRole('button', { name: 'EN' })).toHaveAttribute('aria-pressed', 'true');
    expect(screen.getByRole('button', { name: 'Colour scheme' })).toBeInTheDocument();
    expect(screen.getByRole('switch', { name: 'Animations' })).toHaveAttribute(
      'aria-checked',
      'true',
    );
  });

  it('writes the language and the scheme to the store', async () => {
    renderWithProviders(<SettingsView />, { route: '/settings' });
    await userEvent.click(screen.getByRole('button', { name: 'RU' }));
    expect(useAppStore.getState().language).toBe('ru');

    await userEvent.click(screen.getByRole('switch', { name: 'Animations' }));
    expect(useAppStore.getState().animationsEnabled).toBe(false);
  });

  it('shows where the log files are', async () => {
    renderWithProviders(<SettingsView />, { route: '/settings' });
    expect(await screen.findByText('(browser demo: the console)')).toBeInTheDocument();
  });

  it('explains that transfer needs the desktop app instead of failing silently', async () => {
    renderWithProviders(
      <>
        <SettingsView />
        <Toaster />
      </>,
      { route: '/settings' },
    );
    await userEvent.click(screen.getByRole('button', { name: 'Export collection' }));
    await waitFor(() =>
      expect(screen.getByText('Export and import need the desktop app.')).toBeInTheDocument(),
    );
  });
});
