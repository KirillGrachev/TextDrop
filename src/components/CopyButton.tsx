import { writeText } from '@tauri-apps/plugin-clipboard-manager';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { toast } from 'sonner';

import { isTauri } from '@/api/backend';
import type { ArtDto } from '@/api/contracts';
import { toGamePayload } from '@/lib/artPayload';
import { cn } from '@/lib/utils';

interface CopyButtonProps {
  art: ArtDto;
  label: string;
  /** Хук после успешного копирования: инкремент счётчика в базе. */
  onCopied?: () => void;
  className?: string;
  children: ReactNode;
}

/**
 * Копирование арта в буфер обмена: в десктопе — через плагин Tauri,
 * в демо-режиме браузера — через navigator.clipboard.
 * Точка входа одна, чтобы счётчик копирований рос одинаково в обоих режимах.
 */
export function CopyButton({ art, label, onCopied, className, children }: CopyButtonProps) {
  const { t } = useTranslation();

  async function copy() {
    // В буфер уходит игровой payload (строки через пробел): переносы
    // чат VALORANT съедают, а приложение показывает арт построчно само.
    const payload = toGamePayload(art.content);
    try {
      if (isTauri()) {
        await writeText(payload);
      } else {
        await navigator.clipboard.writeText(payload);
      }
      toast.success(t('art.copied'));
      onCopied?.();
    } catch (error) {
      console.error('[TextDrop] буфер обмена недоступен:', error);
      toast.error(t('errors.INTERNAL'));
    }
  }

  return (
    <button
      type="button"
      title={label}
      aria-label={label}
      onClick={(event) => {
        event.stopPropagation();
        void copy();
      }}
      className={cn(
        'grid place-items-center w-8 h-8 rounded-md text-muted transition-colors',
        'hover:bg-primary-soft hover:text-primary',
        className,
      )}
    >
      {children}
    </button>
  );
}
