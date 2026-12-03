import { expect, test } from '@playwright/test';

/**
 * Smoke flow through the browser demo: shell, search, catalog filters, art
 * card, the age gate, the add form, favourites, editing and the settings
 * screen.
 *
 * The suite forces the English dictionary and the light scheme through the
 * persisted store, so assertions do not depend on the host locale or the OS
 * preference. Hash routes are asserted explicitly: the packaged app relies on
 * them for deep links over Tauri's asset protocol.
 */
test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => {
    window.localStorage.setItem(
      'textdrop-store',
      JSON.stringify({
        state: { theme: 'light', language: 'en', animationsEnabled: false },
        version: 0,
      }),
    );
  });
  await page.goto('/');
  await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
});

test('the shell renders the sidebar and the popular rail', async ({ page }) => {
  await expect(page.getByRole('navigation').getByRole('link')).toHaveCount(4);
  await expect(page.getByRole('heading', { name: 'Popular' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Open Cat' })).toBeVisible();
});

test('search navigates to a hash route and filters the catalog', async ({ page }) => {
  const search = page.getByPlaceholder('Search arts...');
  await search.fill('good game');
  await search.press('Enter');

  await expect(page).toHaveURL(/#\/catalog\?q=good(%20|\+)game$/);
  await expect(page.getByTestId('catalog-range')).toHaveText('Showing 1–1 of 1');
  await expect(page.getByRole('button', { name: 'Open Good game' })).toBeVisible();
});

test('a category chip on the art card changes the catalog filter', async ({ page }) => {
  await page.getByRole('button', { name: 'Open Cat' }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'Cat' })).toBeVisible();

  await page.getByRole('button', { name: 'Korea', exact: true }).click();

  await expect(page).toHaveURL(/#\/catalog\?cat=5$/);
  await expect(page.getByTestId('catalog-range')).toHaveText('Showing 1–2 of 2');
  await expect(page.getByRole('button', { name: 'Open Shrug' })).toBeVisible();
});

test('a deep link survives a reload', async ({ page }) => {
  await page.goto('/#/art/1');
  await expect(page.getByRole('heading', { level: 1, name: 'Cat' })).toBeVisible();

  await page.reload();
  await expect(page.getByRole('heading', { level: 1, name: 'Cat' })).toBeVisible();
});

test('a malformed art id is rejected without a backend round trip', async ({ page }) => {
  await page.goto('/#/art/abc');
  await expect(page.getByRole('heading', { name: 'Art not found' })).toBeVisible();
});

test('the 18+ switch opens the age gate and refuses a minor', async ({ page }) => {
  await page.getByRole('navigation').getByRole('link', { name: 'Catalog' }).click();
  await expect(page.getByTestId('catalog-range')).toHaveText('Showing 1–7 of 7');

  await page.getByRole('switch', { name: '18+ content' }).click();
  const dialog = page.getByRole('dialog', { name: 'Age confirmation' });
  await expect(dialog).toBeVisible();

  await dialog.getByLabel('Your age').fill('16');
  await dialog.getByRole('button', { name: 'I am 18 or older' }).click();
  await expect(dialog.getByRole('alert')).toContainText('from 18');
  await expect(dialog).toBeVisible();

  // A fractional age is not a confirmation either: the gate wants an integer.
  // (Non-numeric text cannot be typed at all — the field is input[type=number].)
  await dialog.getByLabel('Your age').fill('18.5');
  await dialog.getByRole('button', { name: 'I am 18 or older' }).click();
  await expect(dialog).toBeVisible();

  await dialog.getByLabel('Your age').fill('21');
  await dialog.getByRole('button', { name: 'I am 18 or older' }).click();
  await expect(dialog).toHaveCount(0);
  await expect(page.getByTestId('catalog-range')).toHaveText('Showing 1–8 of 8');
});

test('adding an art stores it locally and opens its card', async ({ page }) => {
  await page.getByRole('navigation').getByRole('link', { name: 'Add art' }).click();
  await page.getByLabel('Title', { exact: true }).fill('E2E art');
  await page.getByPlaceholder('Paste your art here...').fill('█▒ █▒\n▒█ █▒');
  await page.getByRole('button', { name: 'Add to collection' }).click();

  await expect(page.getByRole('heading', { level: 1, name: 'E2E art' })).toBeVisible();
  await expect(page).toHaveURL(/#\/art\/\d+$/);
});

test('copying an art increments its counter', async ({ page, context }) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await page.goto('/#/art/8');
  await expect(page.getByRole('heading', { level: 1, name: 'Heart' })).toBeVisible();
  await expect(page.getByTestId('art-copies')).toHaveText('45');

  await page.getByRole('button', { name: 'Copy text' }).click();
  await expect(page.getByTestId('art-copies')).toHaveText('46');
});

test('the colour scheme switch repaints the shell', async ({ page }) => {
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');

  await page.getByRole('navigation').getByRole('link', { name: 'Settings' }).click();
  await page.getByRole('button', { name: 'Colour scheme' }).click();
  await page
    .getByRole('listbox', { name: 'Colour scheme' })
    .getByRole('button', { name: 'Dark' })
    .click();

  await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
});

test('the language switch also updates the document language', async ({ page }) => {
  await expect(page.locator('html')).toHaveAttribute('lang', 'en');

  await page.getByRole('navigation').getByRole('link', { name: 'Settings' }).click();
  await page.getByRole('button', { name: /^ru$/i }).click();

  await expect(page.locator('html')).toHaveAttribute('lang', 'ru');
  await expect(page.getByRole('navigation').getByRole('link', { name: 'Каталог' })).toBeVisible();
});

test('About links to the settings screen instead of duplicating it', async ({ page }) => {
  await page.getByRole('button', { name: 'About' }).click();
  const dialog = page.getByRole('dialog', { name: 'About' });
  await expect(dialog.getByRole('button', { name: 'Colour scheme' })).toHaveCount(0);

  await dialog.getByRole('button', { name: 'Open settings' }).click();
  await expect(page).toHaveURL(/#\/settings$/);
  await expect(page.getByRole('heading', { level: 1, name: 'Settings' })).toBeVisible();
});

test('the catalog keeps its filters in the URL across a reload', async ({ page }) => {
  await page.goto('/#/catalog?cat=5&sort=title');
  await expect(page.getByTestId('catalog-range')).toHaveText('Showing 1–2 of 2');

  await page.reload();
  await expect(page.getByTestId('catalog-range')).toHaveText('Showing 1–2 of 2');
  await expect(page.getByRole('button', { name: 'Korea', exact: true })).toHaveAttribute(
    'aria-pressed',
    'true',
  );
});

test('Ctrl+K focuses the hero search on Home', async ({ page }) => {
  await page.keyboard.press('ControlOrMeta+k');
  await expect(page.getByPlaceholder('Search arts...')).toBeFocused();
  await expect(page).not.toHaveURL(/#\/catalog/);
});

test('Ctrl+K from another screen opens the catalog search', async ({ page }) => {
  await page.getByRole('navigation').getByRole('link', { name: 'Add art' }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'Add text art' })).toBeVisible();
  await page.keyboard.press('ControlOrMeta+k');
  await expect(page).toHaveURL(/#\/catalog$/);
  await expect(page.getByTestId('catalog-search')).toBeFocused();
});

test('a favourite survives navigation and filters the catalog', async ({ page }) => {
  await page.goto('/#/art/1');
  await page.getByTestId('art-favorite').click();
  await expect(page.getByTestId('art-favorite')).toHaveAttribute('aria-pressed', 'true');

  await page.getByRole('navigation').getByRole('link', { name: 'Catalog' }).click();
  await page.getByRole('button', { name: 'Favourites', exact: true }).click();
  await expect(page).toHaveURL(/fav=1/);
  await expect(page.getByTestId('catalog-range')).toHaveText('Showing 1–1 of 1');
  await expect(page.getByRole('button', { name: 'Open Cat' })).toBeVisible();
});

test('a local art can be edited and deleted', async ({ page }) => {
  await page.getByRole('navigation').getByRole('link', { name: 'Add art' }).click();
  await page.getByLabel('Title', { exact: true }).fill('Editable');
  await page.getByPlaceholder('Paste your art here...').fill('▒▒▒');
  await page.getByRole('button', { name: 'Add to collection' }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'Editable' })).toBeVisible();

  await page.getByRole('button', { name: 'Edit' }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'Edit art' })).toBeVisible();
  await page.getByLabel('Title', { exact: true }).fill('Edited');
  await page.getByRole('button', { name: 'Save changes' }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'Edited' })).toBeVisible();

  page.once('dialog', (dialog) => void dialog.accept());
  await page.getByRole('button', { name: 'Delete' }).click();
  await expect(page).toHaveURL(/#\/catalog$/);
  await expect(page.getByRole('button', { name: 'Open Edited' })).toHaveCount(0);
});

test('the add form points at an existing work with the same text', async ({ page }) => {
  await page.goto('/#/art/1');
  const text = await page.getByTestId('art-text').innerText();

  await page.getByRole('navigation').getByRole('link', { name: 'Add art' }).click();
  await page.getByPlaceholder('Paste your art here...').fill(text);
  await expect(page.getByTestId('add-duplicate')).toBeVisible();
  await page.getByRole('button', { name: 'Open it' }).click();
  await expect(page).toHaveURL(/#\/art\/1$/);
});

test('the settings screen reports that transfer needs the desktop app', async ({ page }) => {
  await page.getByRole('navigation').getByRole('link', { name: 'Settings' }).click();
  await expect(page.getByRole('heading', { name: 'Diagnostics' })).toBeVisible();

  await page.getByRole('button', { name: 'Export collection' }).click();
  await expect(page.getByText('Export and import need the desktop app.')).toBeVisible();
});
