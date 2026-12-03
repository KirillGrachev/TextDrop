import { Copy, Heart } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { useNavigate } from 'react-router-dom';

import type { ArtDto } from '@/api/contracts';
import { CopyButton } from '@/components/CopyButton';
import { useReportCopy, useSetFavorite } from '@/hooks/useCatalog';
import { formatCount } from '@/lib/format';
import { cn } from '@/lib/utils';

/**
 * Work card in the grid: art, title, copy counter, favourite and copy buttons.
 *
 * The card is an <article> with sibling buttons, not a button wrapping a
 * button: nested interactive elements are invalid HTML, and browsers move the
 * inner button out of the outer one, which broke keyboard focus and the copy
 * click target. The heart is the favourite mark; the copy counter sits next to
 * a copy glyph, so the two are no longer confused.
 */
export function ArtCard({ art }: { art: ArtDto }) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const reportCopy = useReportCopy();
  const setFavorite = useSetFavorite();
  const lines = art.content.split('\n').length;

  return (
    <article
      className="group flex flex-col rounded-xl border border-border bg-card p-3
                 hover:border-primary/50 hover:shadow-lg hover:shadow-primary/5 transition"
    >
      <button
        type="button"
        onClick={() => navigate(`/art/${art.id}`)}
        aria-label={t('card.open', { title: art.title })}
        className="relative h-[110px] w-full overflow-hidden rounded-lg bg-background/70 p-2 text-left
                   focus-visible:outline-2 focus-visible:outline-primary"
      >
        <pre className="art-pre text-[9px] text-foreground/85" aria-hidden>
          {art.content}
        </pre>
        <span className="sr-only">{t('art.textAria', { lines })}</span>
        <div className="absolute inset-x-0 bottom-0 h-6 bg-gradient-to-t from-card to-transparent" />
      </button>

      <p className="mt-2 truncate text-[13px] font-bold text-foreground" title={art.title}>
        {art.title}
      </p>

      <div className="mt-1 flex items-center gap-2 text-muted">
        <span
          className="flex items-center gap-1.5 text-[12px] font-semibold"
          title={t('card.copies')}
        >
          <Copy size={12} className="text-muted/70" aria-hidden />
          {formatCount(art.copies + art.sourceCopies)}
        </span>
        <span className="ml-auto flex items-center gap-1">
          <button
            type="button"
            aria-pressed={art.favorite}
            aria-label={art.favorite ? t('card.unfavorite') : t('card.favorite')}
            onClick={() => setFavorite.mutate({ id: art.id, favorite: !art.favorite })}
            className={cn(
              'grid place-items-center w-8 h-8 rounded-md transition-colors hover:bg-primary-soft',
              art.favorite ? 'text-primary' : 'text-muted hover:text-primary',
            )}
          >
            <Heart size={14} fill={art.favorite ? 'currentColor' : 'none'} />
          </button>
          <CopyButton
            art={art}
            label={t('card.copy')}
            onCopied={() => reportCopy.mutate(art.id)}
            className="opacity-70 group-hover:opacity-100"
          >
            <Copy size={14} />
          </CopyButton>
        </span>
      </div>
    </article>
  );
}
