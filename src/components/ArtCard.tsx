import { Copy, Heart } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { useNavigate } from 'react-router-dom';

import type { ArtDto } from '@/api/contracts';
import { CopyButton } from '@/components/CopyButton';
import { useReportCopy } from '@/hooks/useCatalog';
import { formatCount } from '@/lib/format';

/**
 * Work card in the grid: art, title, copy counter, copy button.
 *
 * The card is an <article> with two sibling buttons, not a button wrapping a
 * button: nested interactive elements are invalid HTML, and browsers move the
 * inner button out of the outer one, which broke both keyboard focus and the
 * copy click target.
 */
export function ArtCard({ art }: { art: ArtDto }) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const reportCopy = useReportCopy();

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
        <div className="absolute inset-x-0 bottom-0 h-6 bg-gradient-to-t from-card to-transparent" />
      </button>

      <div className="mt-2.5 flex items-center gap-3 text-muted">
        <span className="flex items-center gap-1.5 text-[12px] font-semibold">
          <Heart size={13} className="text-primary/70" />
          {formatCount(art.copies + art.sourceCopies)}
        </span>
        <span className="ml-auto">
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
