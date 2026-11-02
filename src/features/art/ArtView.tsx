import { ArrowLeft, Copy, Heart } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { Link, useNavigate, useParams } from 'react-router-dom';

import { reportCopy } from '@/api/arts';
import { ArtCard } from '@/components/ArtCard';
import { CopyButton } from '@/components/CopyButton';
import { useArt, useSimilar } from '@/hooks/useCatalog';
import { formatCount } from '@/lib/format';

/** Карточка арта: превью, копирование, категории-чипы и похожие работы. */
export function ArtView() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { id } = useParams<{ id: string }>();
  const artId = Number.parseInt(id ?? '', 10);

  const art = useArt(Number.isFinite(artId) ? artId : -1);
  const similar = useSimilar(Number.isFinite(artId) ? artId : -1);

  return (
    <div className="p-8 flex flex-col gap-6">
      <Link
        to="/catalog"
        className="flex items-center gap-2 text-sm font-semibold text-muted hover:text-foreground transition-colors w-fit"
      >
        <ArrowLeft size={15} />
        {t('art.back')}
      </Link>

      {art.data ? (
        <div className="grid grid-cols-1 lg:grid-cols-[1fr_340px] gap-6">
          <div className="rounded-xl border border-border bg-card p-6 overflow-auto max-h-[520px]">
            <pre className="art-pre text-[13px] text-foreground">{art.data.content}</pre>
          </div>

          <aside className="flex flex-col gap-4">
            <h1 className="text-2xl font-extrabold tracking-tight">{art.data.title}</h1>

            <div className="flex items-center gap-3 text-muted text-sm font-semibold">
              <span className="flex items-center gap-1.5">
                <Heart size={14} className="text-primary/70" />
                {formatCount(art.data.copies)}
              </span>
              {art.data.author && (
                <span className="text-muted/80">
                  {t('art.author')}: {art.data.author}
                </span>
              )}
            </div>

            <CopyButton
              art={art.data}
              label={t('art.copy')}
              onCopied={() => void reportCopy(art.data!.id)}
              className="w-full h-11 flex items-center justify-center gap-2 rounded-lg bg-primary text-white
                         hover:bg-primary hover:brightness-110"
            >
              <Copy size={16} />
              <span className="text-sm font-bold">{t('art.copy')}</span>
            </CopyButton>

            {art.data.categories.length > 0 && (
              <div className="flex flex-wrap gap-2">
                {art.data.categories.map((category) => (
                  <button
                    key={category.id}
                    type="button"
                    onClick={() => navigate(`/catalog?cat=${category.id}`)}
                    className="px-3 h-8 rounded-full bg-primary-soft text-primary text-[12px] font-bold
                               hover:brightness-95 transition"
                  >
                    {category.title}
                  </button>
                ))}
              </div>
            )}
          </aside>
        </div>
      ) : (
        !art.isLoading && (
          <div className="rounded-xl border border-border bg-card/60 p-6 text-sm text-muted">
            {t('art.notFound')} <span className="font-mono text-foreground">#{id ?? '—'}</span>
          </div>
        )
      )}

      {similar.data && similar.data.length > 0 && (
        <section>
          <h2 className="text-lg font-extrabold mb-4">{t('art.similar')}</h2>
          <div className="grid gap-4 grid-cols-[repeat(auto-fill,minmax(210px,1fr))]">
            {similar.data.map((item) => (
              <ArtCard key={item.id} art={item} />
            ))}
          </div>
        </section>
      )}
    </div>
  );
}
