import { describe, it } from 'vitest';

import { ArtCard } from '@/components/ArtCard';
import { DEMO_ARTS } from '@/api/demo/fixtures';
import { AboutModal } from '@/features/about/AboutModal';
import { AddView } from '@/features/add/AddView';
import { ArtView } from '@/features/art/ArtView';
import { CatalogView } from '@/features/catalog/CatalogView';
import { HomeView } from '@/features/home/HomeView';
import { SettingsView } from '@/features/settings/SettingsView';
import { expectNoA11yViolations } from '@/test/a11y';

/**
 * Accessibility of every screen, checked with axe on the rendered DOM.
 *
 * One file so a new screen is added in one place; each case renders the real
 * screen against the demo backend, exactly as the browser flow does.
 */
describe('accessibility', () => {
  it('Home has no violations', async () => {
    await expectNoA11yViolations(<HomeView />, { route: '/' });
  });

  it('the catalog has no violations', async () => {
    await expectNoA11yViolations(<CatalogView />, { route: '/catalog' });
  });

  it('the art card has no violations', async () => {
    await expectNoA11yViolations(<ArtView />, { route: '/art/1', path: '/art/:id' });
  });

  it('the add form has no violations', async () => {
    await expectNoA11yViolations(<AddView />, { route: '/add' });
  });

  it('Settings has no violations', async () => {
    await expectNoA11yViolations(<SettingsView />, { route: '/settings' });
  });

  it('About has no violations', async () => {
    await expectNoA11yViolations(<AboutModal onClose={() => {}} />, { route: '/' });
  });

  it('a catalog card has no violations', async () => {
    await expectNoA11yViolations(<ArtCard art={DEMO_ARTS[0]} />, { route: '/' });
  });
});
