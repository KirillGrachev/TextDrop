import { ArrowLeft, Copy, Heart } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { Link, useNavigate, useParams } from 'react-router-dom';

import { ArtCard } from '@/components/ArtCard';
import { CopyButton } from '@/components/CopyButton';
import { useArt, useReportCopy, useSimilar } from '@/hooks/useCatalog';
import { formatCount } from '@/lib/format';

/** Art card: preview, copying, category chips and similar work. */
export function ArtView() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { id } = useParams<{ id: string }>();
  const reportCopy = useReportCopy();
  const artId = Number(id);

  const art = useArt(artId);
  const similar = useSimilar(artId);
  const current = art.data;

  return (
    <div className="p-8 flex flex-col gap-6">
      <Link
        to="/catalog"
        className="flex items-center gap-2 text-sm font-semibold text-muted hover:text-foreground transition-colors w-fit"
      >
        <ArrowLeft size={15} />
        {t('art.back')}
      </Link>

      {current ? (
        <div className="grid grid-cols-1 lg:grid-cols-[1fr_340px] gap-6">
          <div className="rounded-xl border border-border bg-card p-6 overflow-auto max-h-[520px]">
            <pre className="art-pre text-[13px] text-foreground">{current.content}</pre>
          </div>

          <aside className="flex flex-col gap-4">
            <h1 className="text-2xl font-extrabold tracking-tight">{current.title}</h1>

            <div className="flex items-center gap-3 text-muted text-sm font-semibold">
              <span className="flex items-center gap-1.5">
                <Heart size={14} className="text-primary/70" />
                <span data-testid="art-copies">
                  {formatCount(current.copies + current.sourceCopies)}
                </span>
              </span>
              {current.author && (
                <span className="text-muted/80">
                  {t('art.author')}: {current.author}
                </span>
              )}
            </div>

            <CopyButton
              art={current}
              label={t('art.copy')}
              onCopied={() => reportCopy.mutate(current.id)}
              className="w-full h-11 flex items-center justify-center gap-2 rounded-lg bg-primary text-white
                         hover:bg-primary hover:brightness-110"
            >
              <Copy size={16} />
              <span className="text-sm font-bold">{t('art.copy')}</span>
            </CopyButton>

            {current.categories.length > 0 && (
              <div className="flex flex-wrap gap-2">
                {current.categories.map((category) => (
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
            <h1 className="text-lg font-extrabold text-foreground">{t('art.notFound')}</h1>
            <p className="mt-1 font-mono">#{id ?? '—'}</p>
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
