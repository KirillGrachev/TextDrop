import { Copy, Heart } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { useNavigate } from 'react-router-dom';

import { reportCopy } from '@/api/arts';
import type { ArtDto } from '@/api/contracts';
import { CopyButton } from '@/components/CopyButton';
import { formatCount } from '@/lib/format';

/**
 * Карточка работы в сетке: арт, заголовок, счётчик копирований, копирование.
 * Клик по карточке открывает полную карточку; кнопка копирования клик гасит.
 */
export function ArtCard({ art }: { art: ArtDto }) {
  const { t } = useTranslation();
  const navigate = useNavigate();

  return (
    <button
      type="button"
      onClick={() => navigate(`/art/${art.id}`)}
      className="group flex flex-col rounded-xl border border-border bg-card p-3 text-left
                 hover:border-primary/50 hover:shadow-lg hover:shadow-primary/5 transition"
    >
      <div className="relative h-[110px] w-full overflow-hidden rounded-lg bg-background/70 p-2">
        <pre className="art-pre text-[9px] text-foreground/85" aria-label={art.title}>
          {art.content}
        </pre>
        <div className="absolute inset-x-0 bottom-0 h-6 bg-gradient-to-t from-card to-transparent" />
      </div>

      <div className="mt-2.5 flex items-center gap-3 text-muted">
        <span className="flex items-center gap-1.5 text-[12px] font-semibold">
          <Heart size={13} className="text-primary/70" />
          {formatCount(art.copies)}
        </span>
        <span className="ml-auto" onClick={(event) => event.stopPropagation()}>
          <CopyButton
            art={art}
            label={t('card.copy')}
            onCopied={() => void reportCopy(art.id)}
            className="opacity-70 group-hover:opacity-100"
          >
            <Copy size={14} />
          </CopyButton>
        </span>
      </div>
    </button>
  );
}
