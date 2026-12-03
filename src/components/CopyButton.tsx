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
  /** Hook after a successful copy: increments the counter in the database. */
  onCopied?: () => void;
  className?: string;
  children: ReactNode;
}

/**
 * Copy an art to the clipboard: through the Tauri plugin on the desktop, and
 * through `navigator.clipboard` in the browser demo. One entry point so the
 * copy counter behaves the same in both modes.
 */
export function CopyButton({ art, label, onCopied, className, children }: CopyButtonProps) {
  const { t } = useTranslation();

  async function copy() {
    // The clipboard receives the game payload (lines joined by spaces): the
    // VALORANT chat eats line breaks, while the app renders the art per line.
    const payload = toGamePayload(art.content);
    try {
      if (isTauri()) {
        await writeText(payload);
      } else {
        await navigator.clipboard.writeText(payload);
      }
    } catch (error) {
      // A clipboard failure is not an internal application error: it has its
      // own message, because the usual cause is a denied permission or a
      // locked clipboard owned by another process.
      console.error('[TextDrop] clipboard unavailable:', error);
      toast.error(t('art.copyFailed'));
      return;
    }
    toast.success(t('art.copied'));
    onCopied?.();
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
