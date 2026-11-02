import { useEffect } from 'react';

import { isTauri } from '@/api/backend';

/**
 * Помечает окружение на <html data-env="desktop|browser">: демо-режим браузера
 * отличается от десктопа (нет IPC), часть UI скрывается по этому признаку.
 */
export function useDesktopEnvironment(): void {
  useEffect(() => {
    document.documentElement.dataset.env = isTauri() ? 'desktop' : 'browser';
  }, []);
}
