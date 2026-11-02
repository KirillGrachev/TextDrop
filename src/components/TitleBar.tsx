import { Minus, Square, X } from 'lucide-react';
import { useTranslation } from 'react-i18next';

import { isTauri } from '@/api/backend';
import { IconButton } from '@/components/ui/IconButton';

/**
 * Кастомный титул-бар: окно живёт без системных декораций
 * (`decorations: false`), поэтому перетаскивание и кнопки управления — наши.
 * В браузере (демо-режим) кнопки скрыты: управлять нечем.
 */
export function TitleBar({ title }: { title: string }) {
  const { t } = useTranslation();
  const desktop = isTauri();

  async function act(action: 'minimize' | 'toggleMaximize' | 'close') {
    if (!desktop) {
      return;
    }
    const { getCurrentWindow } = await import('@tauri-apps/api/window');
    const window = getCurrentWindow();
    if (action === 'minimize') await window.minimize();
    if (action === 'toggleMaximize') await window.toggleMaximize();
    if (action === 'close') await window.close();
  }

  return (
    <div
      data-tauri-drag-region
      className="flex h-11 shrink-0 items-center gap-2 px-3 bg-sidebar border-b border-border/60"
    >
      <div
        data-tauri-drag-region
        className="flex items-center gap-2 min-w-0"
        aria-hidden={false}
      >
        <span className="grid place-items-center w-6 h-6 rounded-md bg-primary text-white shrink-0">
          <FileGlyph />
        </span>
        <span data-tauri-drag-region className="text-sm font-bold tracking-wide truncate">
          {title}
        </span>
      </div>

      {desktop && (
        <div className="ml-auto flex items-center gap-1">
          <IconButton
            label={t('window.minimize')}
            onClick={() => void act('minimize')}
          >
            <Minus size={15} />
          </IconButton>
          <IconButton
            label={t('window.maximize')}
            onClick={() => void act('toggleMaximize')}
          >
            <Square size={13} />
          </IconButton>
          <IconButton label={t('window.close')} onClick={() => void act('close')}>
            <X size={15} />
          </IconButton>
        </div>
      )}
    </div>
  );
}

/** Мини-глиф логотипа: лист с текстом арта (заменится фирменным знаком автора). */
function FileGlyph() {
  return (
    <svg width="13" height="13" viewBox="0 0 24 24" fill="none" aria-hidden>
      <path
        d="M6 2h9l5 5v15a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1V3a1 1 0 0 1 1-1Z"
        stroke="currentColor"
        strokeWidth="2"
        strokeLinejoin="round"
      />
      <path d="M9 13h7M9 17h5" stroke="currentColor" strokeWidth="2" strokeLinecap="round" />
    </svg>
  );
}
