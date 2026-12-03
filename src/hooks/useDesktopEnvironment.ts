import { useEffect } from 'react';

import { isTauri } from '@/api/backend';

/**
 * Mark the environment on `<html data-env="desktop|browser">`.
 *
 * The browser demo has no window controls and no OS clipboard plugin, so a few
 * affordances key off this attribute instead of branching in every component.
 */
export function useDesktopEnvironment(): void {
  useEffect(() => {
    document.documentElement.dataset.env = isTauri() ? 'desktop' : 'browser';
  }, []);
}
