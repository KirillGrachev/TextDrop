import { waitFor } from '@testing-library/react';
import { expect } from 'vitest';
import { axe } from 'vitest-axe';

import { renderWithProviders } from '@/test/utils';

/**
 * Run axe over a rendered screen and fail on any violation.
 *
 * Accessibility is pinned here rather than by a lint plugin: the rules that
 * matter (labels, roles, contrast, names) depend on the rendered DOM, and
 * eslint-plugin-jsx-a11y does not support the ESLint major this repo uses.
 *
 * Colour contrast is checked by axe against the computed style; jsdom does
 * not resolve the Tailwind custom properties, so that rule reports
 * "incomplete" rather than a violation and is left to the manual checklist.
 */
export async function expectNoA11yViolations(
  ui: Parameters<typeof renderWithProviders>[0],
  options: Parameters<typeof renderWithProviders>[1] = {},
) {
  const { container } = renderWithProviders(ui, options);
  // Let the queries settle: an empty screen would pass for the wrong reason.
  await waitFor(() => expect(container.textContent).not.toBe(''));
  const results = await axe(container);
  expect(results.violations).toEqual([]);
  return results;
}
