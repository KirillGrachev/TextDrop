import { useEffect } from 'react';

import { useAppStore, type ThemeName } from '@/store/useAppStore';

/** Resolve `system` against the OS preference. */
export function resolveTheme(theme: ThemeName, prefersDark: boolean): 'light' | 'dark' {
  if (theme === 'system') {
    return prefersDark ? 'dark' : 'light';
  }
  return theme;
}

/**
 * Apply the colour scheme to `<html data-theme>`.
 *
 * The store has carried a `theme` setting since the first commit, but nothing
 * read it: the palette was light-only. Tokens for both schemes live in
 * `index.css`; this hook is the only writer of the attribute.
 */
export function useTheme(): void {
  const theme = useAppStore((state) => state.theme);

  useEffect(() => {
    const media = window.matchMedia('(prefers-color-scheme: dark)');
    const apply = () => {
      document.documentElement.dataset.theme = resolveTheme(theme, media.matches);
    };
    apply();
    if (theme !== 'system') {
      return;
    }
    media.addEventListener('change', apply);
    return () => media.removeEventListener('change', apply);
  }, [theme]);
}
